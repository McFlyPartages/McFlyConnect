[English](05-snippets-et-macros.md) · [Français](../fr/05-snippets-et-macros.md)

# 5. Snippets and macros

Both save you from retyping the same commands, but they work differently.

| | Snippet | Macro |
| --- | --- | --- |
| What it is | A command you reuse, with optional variables. | A sequence of actions (type, press a key, wait…) replayed in a terminal. |
| How you use it | You fill in the variables, **copy** the result and **paste** it yourself. | You select the terminals and click **Run on selected**. |
| Does it run by itself? | **Never.** Nothing is sent to a terminal. | Yes, but only after your confirmation, step by step if you choose. |
| Good for | Long or hard-to-remember commands. | A routine of several steps you do often. |

## Snippets

Open them with **Tools → Snippets**. A snippet has a **Title**, a **Description**, the **Command**, **Tags** and **Variables**. A variable is written `${name}` in the command: a name made of letters, digits and underscores, starting with a letter. McFlyConnect detects the variables by itself and lists them.

### Example: "Service logs"

Goal: show the last 100 lines of the journal of any systemd service, by only typing the service name.

1. Open **Tools → Snippets** and click **New**.
2. **Title**: `Service logs`
3. **Description**: `Show the last 100 log lines of a systemd service.`
4. **Command**:

   ```text
   journalctl -u ${service} -n 100 --no-pager
   ```

5. **Tags**: `logs, systemd` (separated by commas).
6. **Variables**: you can leave it empty; the variable `service` is detected from the command, added to the field automatically and listed in the **Preview** area.
7. Click **Save snippet**.

To use it:

1. Open the snippet. In the **Preview** area, type `ssh` in the field **Value for service**. The preview now reads `journalctl -u ssh -n 100 --no-pager`.
2. Click **Copy rendered**.
3. Click in your terminal and paste (`Ctrl+Shift+V` on Windows and Linux, `Cmd+V` on macOS). The line appears after the prompt, ready for you to read and validate with Enter:

   ```text
   mcflyconnect@mcflyconnect-build:~$ journalctl -u ssh -n 100 --no-pager
   ```

If you leave a variable empty, `${service}` stays as it is in the copied text. Do not put passwords or tokens in a snippet.

![The Snippets window with the Service logs snippet.](../images/snippets.en.png)

## Macros

Open them with **Tools → Macros** (by default `Ctrl+Shift+M`). A macro has a **Title**, a **Description**, **Tags**, an **Approval policy** and up to 64 **actions**.

### The actions

Add them with the buttons under the list. Each step runs in order.

| Button | Action | What happens |
| --- | --- | --- |
| **Text** | **Send text** | The text is typed into the terminal exactly as entered, **without** pressing Enter. |
| **Command** | **Execute command** | The text is typed and Enter is pressed: the command runs. |
| **Key** | **Send key** | One key: Enter, Escape, Tab, Backspace, Ctrl+C, Ctrl+D or an arrow. |
| **Wait** | **Wait** | Pauses for a number of milliseconds (from 1 to 300 000; 1 000 = one second). |
| **Open** | **Open saved session** | Opens a saved session. |
| **Switch** | **Switch workspace** | Brings another terminal tab to the front. |

A macro **does not know when a command is finished**: **Wait** is a fixed delay, so choose it generously.

### Approval policy

| Policy | What it does |
| --- | --- |
| **Confirm before run** | One confirmation before the whole sequence. The message lists the target terminals. |
| **Confirm every action** | A confirmation before **each** action. Declining stops the macro: the following actions do not run. |

Commands typed into a terminal are executed with your rights on the remote machine. That is why a macro that contains **Execute command**, **Open saved session** or **Switch workspace** shows a reinforced warning ("includes command or session-control actions") before it starts, and why nothing ever starts without a confirmation. Choose **Confirm every action** for anything destructive or that you run for the first time. A running macro shows a banner with **Cancel macro**; earlier actions may already have run.

### Choosing the targets

Under **Explicit targets**, tick the connected terminals the macro will act on (local and SSH terminals; RDP and VNC tabs are not eligible). Open the connection **before** running the macro: **Open saved session** opens a session but does not change the targets selected beforehand.

### Example: "Debian update"

Goal: refresh the package lists, wait, then upgrade the packages of a Debian server, with a check at each step.

Before you start: connect to the server (for example the saved session `web-01` at `192.0.2.10`). The macro runs in that terminal, whose prompt looks like this:

```text
mcflyconnect@mcflyconnect-build:~$
```

**Important:** this macro assumes that `sudo` does **not** ask for a password (passwordless sudo for this account, or a root session). If `sudo` asked for a password, the next text sent by the macro would be typed into the password prompt. Never put a password in a macro.

1. Open **Tools → Macros** and click **New**.
2. **Title**: `Debian update`
3. **Description**: `Refresh package lists and upgrade the system.`
4. **Tags**: `debian, maintenance`
5. **Approval policy**: **Confirm every action**.
6. Add five actions, in this order, with the **Text**, **Key** and **Wait** buttons:

   | # | Type | Value |
   | --- | --- | --- |
   | 1 | **Send text** | `sudo apt update` |
   | 2 | **Send key** | Enter |
   | 3 | **Wait** | `5000` (5 seconds) |
   | 4 | **Send text** | `sudo apt upgrade` |
   | 5 | **Send key** | Enter |

7. Under **Explicit targets**, tick the terminal of the server.
8. Click **Save macro**, then **Run on selected**.

**Send text** followed by **Send key** Enter does what the single **Execute command** action does (type the line and press Enter). The example uses two actions so that each step is visible, and so that **Confirm every action** lets you check the text before the Enter key. A macro made only of **Send text**, **Send key** and **Wait** does not show the reinforced warning described above; one that contains **Execute command** does.

McFlyConnect first asks you to confirm the run on the selected terminal. Then, before each of the five actions, it asks "Approve macro action 1/5 …": answer yes to continue, or cancel to stop. The 5-second wait is a fixed delay: on a slow connection `apt update` may take longer, so increase it (for example `30000`). When `apt upgrade` has started, it waits for your answer to its own question ("Do you want to continue? [Y/n]") in the terminal: the macro is finished, the terminal is yours. If you prefer a fully unattended upgrade, type `sudo apt upgrade -y` instead, only on a server you trust.

![The Macros window with the Debian update macro.](../images/macros.en.png)

### Recording a macro

Instead of typing the actions, you can record them: in the terminal, open the **…** menu and choose **Record a macro**, type what you want, then **Stop macro recording**. The captured actions open for review before you save them. Recording stops at 64 actions.
