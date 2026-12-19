[English](02-sessions-et-sections.md) · [Français](../fr/02-sessions-et-sections.md)

# 2. Sessions and sections

A **session** is a saved connection profile (host, port, user, authentication, options). **Sections** group sessions in the sidebar.

## Create a session

The usual way is [Quick connect](01-premiers-pas.md#quick-connect): after a successful connection, McFlyConnect asks for a name (**Save this SSH session as**, or the Telnet, serial, RDP and VNC equivalent) and adds the session to the sidebar. For RDP and VNC the password you typed is never saved.

You can also [import](#import-sessions) sessions from MobaXterm or from an OpenSSH configuration file.

## Open, edit, duplicate, delete

- **Open**: click the session in the sidebar.
- **Edit**: use the pencil on the session row (**Edit session**). In the editor you can change the session name, the icon, the section, the tags, the colour, the startup directory and command (SSH and local sessions), notes, and, for SSH, the authentication and the environment variables.
- **Duplicate**: in the editor, click **Duplicate saved profile** and enter a name for the copy.
- **Delete**: use the bin on the session row (**Delete session**); you are asked to confirm.
- **Several at once**: the **Import** menu in the sidebar has **Edit several sessions…**.

![The SSH session editor.](../images/session-editor-ssh.en.png)

The editor shows the **Endpoint** (host and port) as read-only information. **Host, port, jump host and X11 forwarding cannot be changed there.** They are set in [Quick connect](01-premiers-pas.md#quick-connect) (**Advanced options**) and are kept with the session when you save it. To change one of them, connect again from Quick connect, save the session under a new name and delete the old one.

### Icons, favourites and colours

- **Icon**: pick one of the service icons in the editor, or already when you create the session in Quick connect.
- **Favourites**: the star on the session row (**Add to favorites**) marks a favourite. The **Favorites** filter at the top of the sidebar shows only those; **Recent** shows the sessions you used lately.
- **Session color**: marks the session and its tabs on this computer only.

### Startup command

An SSH or local session can run a **Startup command** when it opens. By default McFlyConnect asks you to confirm it each time. **Run the startup command without asking** lifts the question on this computer until the command changes.

## Sections

Sections are the folders of the sidebar. They can be nested (up to 8 levels) and can be empty.

There is no right-click menu. The section actions are small buttons that appear on the section row when you hover over it, each with a tooltip:

1. **Create**: click the **New section** icon next to **Sessions** and type a name. Use `/` for a sub-section, for example `Production/Web`.
2. **Put a session in a section**: either drag the session onto a section (drag and drop), or set the **Folder** field in the session editor.
3. **Rename**: the pencil button on the section row, tooltip **Rename this section**. You can move the section in the tree by changing the path with `/`.
4. **Delete**: the bin button on the section row, tooltip **Delete this section (its sessions are kept)**. Its sessions are kept and moved up to the parent section (or to **Unfiled**).
5. **Fold and unfold**: click a section name, or use **Collapse all sections** and **Expand all sections**. McFlyConnect remembers which sections are folded.

The same row also has buttons to open all of its SSH sessions at once, to choose which ones to open, and to pin the group to the top, and shows the number of sessions it holds.

![Sections in the sidebar: four expanded, one collapsed.](../images/sidebar-sections.en.png)

## Search and filters

The **Search sessions** box filters by name, address, protocol and tags. The **All**, **Favorites** and **Recent** buttons narrow the list further.

## Import sessions

The **Import** menu of the sidebar offers:

- **Import from MobaXterm…**: choose a MobaXterm sessions export (`.mxtsessions`, `.moba` or `.ini`). Review the sessions that can be imported and the entries that are skipped, then import. **Passwords are never read.**
- **Import OpenSSH config…**: import the hosts of an OpenSSH configuration file.
- **Import McFlyConnect export…** and **Export sessions…**: exchange a sessions file **without secrets**. To move secrets as well, use [an encrypted package](06-export-import-paquet.md).
