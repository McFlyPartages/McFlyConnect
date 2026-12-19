#!/usr/bin/env python3
"""Minimal WebDriver walk-through of the release binary (tauri-driver +
WebKitWebDriver), run under Xvfb by `cargo xtask release-check`.

    release-check-webdriver.py BINARY [--keep-going]

Isolated HOME/XDG directories: the user's real data is never touched.
Exit codes: 0 all steps passed, 1 a step failed, 3 the application could not be
driven (reason printed). Standard library only.
"""
import json, os, re, shutil, signal, subprocess, sys, tempfile, time, urllib.request

PORT = 4455


def http(method, path, body=None, timeout=30):
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(f"http://127.0.0.1:{PORT}{path}", data=data, method=method,
                                     headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.loads(response.read().decode() or "{}").get("value")


class Driver:
    def __init__(self, binary):
        payload = {"capabilities": {"alwaysMatch": {"tauri:options": {"application": binary}}}}
        self.sid = http("POST", "/session", payload, timeout=90)["sessionId"]

    def cmd(self, method, path, body=None):
        return http(method, f"/session/{self.sid}{path}", body)

    def script(self, source, *args):
        return self.cmd("POST", "/execute/sync", {"script": source, "args": list(args)})

    def wait(self, source, timeout=20, *args):
        end = time.time() + timeout
        last = None
        while time.time() < end:
            try:
                last = self.script(source, *args)
                if last:
                    return last
            except Exception as error:  # page still loading
                last = repr(error)
            time.sleep(0.3)
        raise AssertionError(f"timeout waiting for: {source[:80]} (last: {last})")

    def quit(self):
        try:
            http("DELETE", f"/session/{self.sid}")
        except Exception:
            pass


SET_SELECT = """
const label = arguments[0], value = arguments[1];
const select = [...document.querySelectorAll('.settings-modal select')].find(s => [...s.options].some(o => o.value === value) && (arguments[2] ? [...s.options].some(o => o.value === arguments[2]) : true));
if (!select) return false;
const setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set;
setter.call(select, value);
select.dispatchEvent(new Event('change', {bubbles: true}));
return select.value === value;
"""


def main():
    binary = sys.argv[1]
    root = tempfile.mkdtemp(prefix="mc-webdriver-")
    for name in ("home", "share", "config", "cache"):
        os.makedirs(os.path.join(root, name))
    env = dict(os.environ, HOME=f"{root}/home", XDG_DATA_HOME=f"{root}/share", XDG_CONFIG_HOME=f"{root}/config",
               XDG_CACHE_HOME=f"{root}/cache", WEBKIT_DISABLE_COMPOSITING_MODE="1", WEBKIT_DISABLE_DMABUF_RENDERER="1",
               LIBGL_ALWAYS_SOFTWARE="1", GDK_BACKEND="x11", NO_AT_BRIDGE="1")
    cargo_bin = os.path.expanduser("~/.cargo/bin")
    real_home = os.environ.get("HOME", "")
    driver_path = shutil.which("tauri-driver") or os.path.join(real_home, ".cargo/bin/tauri-driver")
    native = shutil.which("WebKitWebDriver") or "/usr/bin/WebKitWebDriver"
    if not (os.path.exists(driver_path) and os.path.exists(native)):
        print("CANNOT-DRIVE: tauri-driver or WebKitWebDriver missing")
        return 3
    log = open(os.path.join(root, "tauri-driver.log"), "w")
    proc = subprocess.Popen([driver_path, "--port", str(PORT), "--native-driver", native], env=env,
                            stdout=log, stderr=log, start_new_session=True)
    steps = []
    driver = None
    try:
        for _ in range(50):
            try:
                http("GET", "/status", timeout=2)
                break
            except Exception:
                time.sleep(0.2)
        else:
            raise RuntimeError("tauri-driver did not answer on /status")
        try:
            driver = Driver(binary)
        except Exception as error:
            log.flush()
            tail = open(os.path.join(root, "tauri-driver.log")).read()[-600:]
            print(f"CANNOT-DRIVE: session creation failed: {error!r}; tauri-driver log: {tail}")
            return 3

        def step(name, function):
            try:
                detail = function()
                steps.append((name, True, detail or ""))
            except Exception as error:
                steps.append((name, False, str(error)[:300]))
                raise

        def start():
            driver.wait("return !!document.querySelector('main.app-shell')", 40)
            driver.script("""window.__mcErrors = []; const o = console.error;
              console.error = function(...a){ window.__mcErrors.push(a.map(String).join(' ')); o.apply(console, a); };
              window.addEventListener('error', e => window.__mcErrors.push('error: ' + e.message));
              window.addEventListener('unhandledrejection', e => window.__mcErrors.push('rejection: ' + e.reason));""")
            rect = driver.cmd("GET", "/window/rect")
            assert rect["width"] >= 1100 and rect["height"] >= 680, f"window too small: {rect}"
            return f"window {rect['width']}x{rect['height']}"

        def open_settings(label):
            driver.wait(f"const b = document.querySelector('button[aria-label=\"{label}\"]'); if (b) b.click(); return !!b")
            driver.wait("return !!document.querySelector('.settings-modal')")

        def save_settings():
            driver.script("document.querySelector('.settings-modal button[type=submit]').click()")
            driver.wait("return !document.querySelector('.settings-modal')")

        def to_french():
            open_settings("Settings")
            assert driver.script(SET_SELECT, "language", "fr"), "language select not found"
            save_settings()
            driver.wait("return !!document.querySelector('button[aria-label=\"Réglages\"]')")
            return "button aria-label is now 'Réglages'"

        def to_light():
            open_settings("Réglages")
            assert driver.script(SET_SELECT, "theme", "light", "dark"), "theme select not found"
            save_settings()
            driver.wait("return document.querySelector('main.app-shell').classList.contains('theme-light')")
            background = driver.script("return getComputedStyle(document.body).backgroundColor")
            return f"main.app-shell has theme-light (body background {background})"

        def to_english():
            open_settings("Réglages")
            assert driver.script(SET_SELECT, "language", "en"), "language select not found"
            save_settings()
            driver.wait("return !!document.querySelector('button[aria-label=\"Settings\"]')")
            return "button aria-label is 'Settings' again"

        def no_moba():
            # The terminal shows the host's own prompt (user/host names): not application text.
            text = driver.script("const c = document.body.cloneNode(true); c.querySelectorAll('.xterm').forEach(n => n.remove()); return c.innerText || c.textContent")
            hits = re.findall(r"(?i)moba(?!xterm)\w*", text)
            assert not hits, f"visible text mentions {hits[:3]}"
            return f"{len(text)} characters of visible text checked"

        def console():
            errors = driver.script("return window.__mcErrors || []")
            assert not errors, f"console errors: {errors[:3]}"
            return "no console.error / window error since startup (WebDriver cannot read the earlier console)"

        for name, function in (("startup and window size", start), ("Settings -> French", to_french),
                               ("Settings -> light theme", to_light), ("Settings -> English", to_english),
                               ("no residual 'MOBA' text", no_moba), ("no console errors", console)):
            step(name, function)
        return 0
    except Exception as error:
        if not steps or steps[-1][1]:
            steps.append(("driver", False, repr(error)[:300]))
        return 1
    finally:
        for name, ok, detail in steps:
            print(f"{'OK  ' if ok else 'FAIL'} {name}: {detail}")
        if driver:
            driver.quit()
        try:
            os.killpg(proc.pid, signal.SIGTERM)
        except Exception:
            pass
        shutil.rmtree(root, ignore_errors=True)


sys.exit(main())
