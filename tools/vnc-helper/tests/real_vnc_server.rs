//! Real VNC server scenario (Xvfb + x11vnc on loopback), run by
//! `cargo xtask release-check` with `--ignored`. It needs Xvfb, x11vnc, xev and
//! xdotool; the test fails loudly if one is missing so a skip is never hidden.
use std::io::{BufRead, BufReader};
use std::net::TcpListener as StdListener;
use std::path::Path;
use std::process::{Child, Command as StdCommand, Stdio};
use std::time::{Duration, Instant};

use mcflyconnect_remote_desktop::{
    DesktopProtocol, DisplaySize, HelperCommand, HelperCredential, HelperEvent, HelperState,
    decode_event_frame, encode_command_frame, read_frame, write_credential_frame,
};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use tokio::time::timeout;

const PASSWORD: &str = "release-check-vnc-pw";
const SIZE: DisplaySize = DisplaySize {
    width: 640,
    height: 480,
};

struct Guard(Vec<Child>);
impl Drop for Guard {
    fn drop(&mut self) {
        for child in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn free_port() -> u16 {
    StdListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Removes the leftovers of an X display nobody uses any more, so that a crashed or interrupted run
/// (captures, tests) cannot exhaust the display numbers. Only the current user's own files are ever
/// removed, and only when the display is provably dead: nobody accepts connections on the socket and
/// the process named in the lock file no longer exists. A live display, a file owned by someone else
/// and anything that is not a socket / regular lock file are left alone.
fn clear_stale_display(socket_dir: &Path, lock_dir: &Path, number: u32) {
    use std::os::unix::fs::{FileTypeExt, MetadataExt};
    use std::os::unix::net::UnixStream;
    let me = match std::fs::metadata("/proc/self") {
        Ok(metadata) => metadata.uid(),
        Err(_) => return,
    };
    let socket = socket_dir.join(format!("X{number}"));
    let lock = lock_dir.join(format!(".X{number}-lock"));
    let socket_meta = std::fs::symlink_metadata(&socket).ok();
    let lock_meta = std::fs::symlink_metadata(&lock).ok();
    let mut removable: Vec<&Path> = Vec::new();
    if let Some(meta) = &socket_meta {
        if !meta.file_type().is_socket() || meta.uid() != me {
            return;
        }
        match UnixStream::connect(&socket) {
            Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused => removable.push(&socket),
            _ => return, // alive (or unknown): never touch it
        }
    }
    if let Some(meta) = &lock_meta {
        if !meta.file_type().is_file() || meta.uid() != me {
            return;
        }
        let pid = std::fs::read_to_string(&lock)
            .ok()
            .and_then(|text| text.trim().parse::<u32>().ok());
        if pid.is_some_and(|pid| Path::new(&format!("/proc/{pid}")).exists()) {
            return; // the server of this display is running
        }
        removable.push(&lock);
    }
    for path in removable {
        let _ = std::fs::remove_file(path);
    }
}

fn start_xvfb(guard: &mut Guard) -> u32 {
    for number in 90..130_u32 {
        clear_stale_display(Path::new("/tmp/.X11-unix"), Path::new("/tmp"), number);
        if Path::new(&format!("/tmp/.X{number}-lock")).exists() {
            continue;
        }
        if Path::new(&format!("/tmp/.X11-unix/X{number}")).exists() {
            continue;
        }
        let mut child = StdCommand::new("Xvfb")
            .args([
                &format!(":{number}"),
                "-screen",
                "0",
                "640x480x24",
                "-nolisten",
                "tcp",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("Xvfb must be installed");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if Path::new(&format!("/tmp/.X11-unix/X{number}")).exists() {
                guard.0.push(child);
                return number;
            }
            if child.try_wait().unwrap().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = child.kill();
        let _ = child.wait();
    }
    panic!("no free X display for Xvfb");
}

async fn next_event(stdout: &mut tokio::process::ChildStdout) -> HelperEvent {
    let frame = read_frame(stdout).await.unwrap().unwrap();
    decode_event_frame(&frame).unwrap()
}

async fn send(stdin: &mut tokio::process::ChildStdin, command: HelperCommand) {
    let frame = encode_command_frame(&command).unwrap();
    stdin.write_all(&frame[..]).await.unwrap();
    stdin.flush().await.unwrap();
}

#[tokio::test]
#[ignore = "needs Xvfb, x11vnc, xev and xdotool; run by cargo xtask release-check"]
async fn helper_drives_a_real_x11vnc_server_over_loopback() {
    let mut guard = Guard(Vec::new());
    let display = start_xvfb(&mut guard);
    let display_name = format!(":{display}");

    // A window that logs key events, so keyboard input can be verified.
    let mut xev = StdCommand::new("xev")
        .args([
            "-display",
            &display_name,
            "-geometry",
            "300x200+20+20",
            "-event",
            "keyboard",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("xev must be installed");
    let xev_out = xev.stdout.take().unwrap();
    guard.0.push(xev);
    let (key_tx, key_rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        for line in BufReader::new(xev_out).lines().map_while(Result::ok) {
            if line.contains("KeyPress") || line.contains("keysym") {
                let _ = key_tx.send(line);
            }
        }
    });

    let port = free_port();
    let passwd_dir = std::env::temp_dir().join(format!("mc-vnc-pw-{port}"));
    std::fs::create_dir_all(&passwd_dir).unwrap();
    let passwd_file = passwd_dir.join("passwd");
    let status = StdCommand::new("x11vnc")
        .args(["-storepasswd", PASSWORD, passwd_file.to_str().unwrap()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("x11vnc must be installed");
    assert!(status.success(), "x11vnc -storepasswd failed");
    let vnc = StdCommand::new("x11vnc")
        .args([
            "-display",
            &display_name,
            "-localhost",
            "-rfbport",
            &port.to_string(),
            "-rfbauth",
            passwd_file.to_str().unwrap(),
            "-forever",
            "-noxdamage",
            "-shared",
            "-quiet",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("x11vnc must be installed");
    guard.0.push(vnc);
    let deadline = Instant::now() + Duration::from_secs(10);
    while std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
        assert!(
            Instant::now() < deadline,
            "x11vnc never listened on loopback"
        );
        std::thread::sleep(Duration::from_millis(100));
    }

    let mut child = Command::new(env!("CARGO_BIN_EXE_mcflyconnect-vnc-helper"))
        .args([
            "--mcflyconnect-protocol",
            "vnc",
            "--host",
            "127.0.0.1",
            "--port",
            &port.to_string(),
            "--width",
            "640",
            "--height",
            "480",
            "--quality",
            "balanced",
            "--reconnect-disabled",
            "--reconnect-attempts",
            "1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    assert!(matches!(
        next_event(&mut stdout).await,
        HelperEvent::Hello { .. }
    ));
    assert!(matches!(
        next_event(&mut stdout).await,
        HelperEvent::State {
            state: HelperState::Starting
        }
    ));
    send(
        &mut stdin,
        HelperCommand::Start {
            protocol: DesktopProtocol::Vnc,
            display: SIZE,
        },
    )
    .await;
    write_credential_frame(&mut stdin, &HelperCredential::new(PASSWORD))
        .await
        .unwrap();

    // 1. Connection, authentication and a real, non-uniform frame.
    let mut active = false;
    let mut frame_ok = false;
    for _ in 0..40 {
        match timeout(Duration::from_secs(8), next_event(&mut stdout)).await {
            Ok(HelperEvent::State {
                state: HelperState::Active,
            }) => active = true,
            Ok(HelperEvent::Framebuffer {
                width,
                height,
                pixels,
            }) => {
                let first = pixels[..4].to_vec();
                let varied = pixels.chunks(4).any(|pixel| pixel != first.as_slice());
                if width == 640 && height == 480 && varied {
                    frame_ok = true;
                }
            }
            Ok(
                HelperEvent::State { .. }
                | HelperEvent::Diagnostic { .. }
                | HelperEvent::Capabilities { .. }
                | HelperEvent::Clipboard { .. },
            ) => {}
            Ok(other) => panic!("unexpected helper event: {other:?}"),
            Err(_) => break,
        }
        if active && frame_ok {
            break;
        }
    }
    assert!(active, "helper never became active against x11vnc");
    assert!(
        frame_ok,
        "helper never received a 640x480 non-uniform frame"
    );

    // 2. Pointer input reaches the X server.
    send(
        &mut stdin,
        HelperCommand::Pointer {
            x: 120,
            y: 90,
            buttons: 0,
        },
    )
    .await;
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut location = String::new();
    while Instant::now() < deadline {
        let output = StdCommand::new("xdotool")
            .env("DISPLAY", &display_name)
            .arg("getmouselocation")
            .output()
            .expect("xdotool must be installed");
        location = String::from_utf8_lossy(&output.stdout).into_owned();
        if location.starts_with("x:120 y:90") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(
        location.starts_with("x:120 y:90"),
        "pointer not transmitted: {location}"
    );

    // 3. Keyboard input (X11 keysym 0x61 = 'a') reaches the window under the pointer.
    send(
        &mut stdin,
        HelperCommand::Key {
            scancode: 0x61,
            pressed: true,
        },
    )
    .await;
    send(
        &mut stdin,
        HelperCommand::Key {
            scancode: 0x61,
            pressed: false,
        },
    )
    .await;
    let key_line = key_rx.recv_timeout(Duration::from_secs(5));
    assert!(key_line.is_ok(), "no key event reached the X window");
    let mut all = key_line.unwrap();
    while let Ok(line) = key_rx.recv_timeout(Duration::from_millis(500)) {
        all.push_str(&line);
    }
    assert!(all.contains("keysym 0x61"), "unexpected key events: {all}");

    // 4. Resize: VNC server-side resize is documented as unsupported; the helper must say so.
    send(
        &mut stdin,
        HelperCommand::Resize {
            display: DisplaySize {
                width: 800,
                height: 600,
            },
        },
    )
    .await;
    let mut diagnostic = false;
    for _ in 0..40 {
        match timeout(Duration::from_secs(2), next_event(&mut stdout)).await {
            Ok(HelperEvent::Diagnostic { message, .. }) if message.contains("resize") => {
                diagnostic = true;
                break;
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    assert!(diagnostic, "no explicit resize diagnostic from the helper");

    send(&mut stdin, HelperCommand::Stop).await;
    let _ = std::fs::remove_dir_all(&passwd_dir);
}

#[test]
fn stale_x_displays_are_cleaned_but_live_ones_are_kept() {
    use std::os::unix::net::UnixListener;
    let dir = std::env::temp_dir().join(format!("mc-stale-x-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let make_stale_socket = |number: u32| {
        let path = dir.join(format!("X{number}"));
        drop(UnixListener::bind(&path).unwrap()); // the file stays, nobody listens
        path
    };
    // 91: dead socket + lock of a process that does not exist: removed.
    let (stale_socket, stale_lock) = (make_stale_socket(91), dir.join(".X91-lock"));
    std::fs::write(&stale_lock, "999999999\n").unwrap();
    clear_stale_display(&dir, &dir, 91);
    assert!(!stale_socket.exists() && !stale_lock.exists());
    // 92: socket with an answering server: kept, with its lock.
    let live = dir.join("X92");
    let _listener = UnixListener::bind(&live).unwrap();
    std::fs::write(dir.join(".X92-lock"), format!("{}\n", std::process::id())).unwrap();
    clear_stale_display(&dir, &dir, 92);
    assert!(live.exists() && dir.join(".X92-lock").exists());
    // 93: dead socket but the lock names a live process: kept (the server may be restarting).
    let socket = make_stale_socket(93);
    std::fs::write(dir.join(".X93-lock"), format!("{}\n", std::process::id())).unwrap();
    clear_stale_display(&dir, &dir, 93);
    assert!(socket.exists() && dir.join(".X93-lock").exists());
    // 94: a plain file named like a socket is not ours to delete.
    std::fs::write(dir.join("X94"), b"not a socket").unwrap();
    clear_stale_display(&dir, &dir, 94);
    assert!(dir.join("X94").exists());
    // 95: nothing there: nothing happens.
    clear_stale_display(&dir, &dir, 95);
    let _ = std::fs::remove_dir_all(&dir);
}
