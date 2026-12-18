# Kopler Wiki

Kopler is a small desktop scratchpad for notes, tasks, screenshots, snippets, and reusable prompts. Your content stays on your device, and no account is required.

- [Download the latest release](https://github.com/ToolsLib/kopler/releases/latest)
- [Source code](https://github.com/ToolsLib/kopler)
- [Report an issue](https://github.com/ToolsLib/kopler/issues)

## Contents

- [Getting started](#getting-started)
- [Organizing notes and tasks](#organizing-notes-and-tasks)
- [Markdown and coding-assistant workflows](#markdown-and-coding-assistant-workflows)
- [Working with images](#working-with-images)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Backups and moving to another computer](#backups-and-moving-to-another-computer)
- [Privacy and updates](#privacy-and-updates)
- [Troubleshooting and known limitations](#troubleshooting-and-known-limitations)

## Getting started

1. Download and install Kopler for your operating system.
2. Open Kopler and select **Inbox** or a project tab.
3. Enter your text, paste an image, or drag image files into the capture box.
4. Choose **Note** or **Task**.
5. Click **Save**, or press **Ctrl+Enter** on Windows/Linux or **Command+Enter** on macOS.

Your item is saved in the currently selected tab.

Use the pencil icon to edit an item. Changes are saved automatically; the checkmark saves pending changes and closes the editor. Use the checkbox to complete or reopen a task.

Closing the main window hides Kopler. To exit completely, use **Settings → Quit Kopler** or the tray menu.

In **Settings → General**, choose **System**, **Light**, **Dark**, or **Time of day** appearance. System follows your desktop's appearance. Time of day uses light from 07:00 to 19:00 and dark the rest of the day, based on your computer's local time. It switches both the main window and image viewer automatically.

Settings has **General**, **Updates**, and **Data** sections. Use **Search settings** to find options across all sections, including terms such as “theme”, “keyboard”, and “backup”. Press Escape to clear a search; press it again to close settings.

## Organizing notes and tasks

**Inbox** holds items that are not assigned to a project. Use the **+** button beside the tabs to create a project. Kopler switches to it immediately and retains your unfinished draft.

Right-click a project tab to rename or delete it. Middle-click also removes a project. Empty projects close immediately. Projects containing items or an unfinished draft require confirmation, and their contents move to Inbox. Inbox cannot be removed.

Use the search button or **Ctrl/Command+F** to reveal search and filters:

- **All** shows notes and tasks, including completed tasks.
- **Active** excludes completed tasks.
- **Completed** shows completed tasks.
- **All projects** searches across projects.

The selected tab's badge shows the number of items matching the current view. Search and filters are retained when you collapse their controls.

### Deleting an item

Click an item's Delete icon to open its confirmation dialog. **Ctrl-click** on Windows/Linux or **Command-click** on macOS deletes immediately without confirmation.

Both paths save pending edits first. **Undo** remains available for ten seconds during the current session.

## Markdown and coding-assistant workflows

Kopler supports Markdown headings, emphasis, lists, task lists, fenced code blocks, tables, and web links. Saved notes display formatted Markdown; editing and copying preserve the original source.

For example:

````markdown
# Review checklist

- [ ] Reproduce the issue
- [ ] Check the relevant tests
- [ ] Summarize the change

```sh
npm test
```
````

Use Kopler to keep reusable prompts, debugging notes, commands, and review checklists. Kopler does not send content to an AI service: you choose what to copy into another app.

Copying uses the current editor contents without forcing a save or making the editors read-only. Normal autosave continues independently.

HTML is not executed, and remote Markdown images are not downloaded.

## Working with images

Paste an image into the capture box or an item being edited, or drag image files into the capture box. Images can be saved with text or on their own.

Click a thumbnail to open a separate image viewer. Resize the viewer, use **Fit** or **100%**, zoom in, and drag to pan. Use the copy icon on a thumbnail to copy that image directly; the viewer also has a **Copy image** button.

To remove an attachment, edit the item and click the image's **×** button.

### Image limits

- Up to eight images per item.
- Up to 8 MiB per image as PNG.
- Up to 16 megapixels per image.
- Supported image inputs are normalized to still PNG images. GIF animation is not preserved.

### Pasting text and images into another app

The destination decides which clipboard content it accepts. On Windows, mixed copy provides plain text and the first image as native PNG/bitmap, without HTML. A destination may paste only one representation.

The tested Codex input pastes only text from a mixed copy. For that workflow:

1. Use **Copy text only** and paste the text into the destination.
2. Use the copy icon on the image thumbnail and paste the image separately.
3. Repeat for additional images.

Mixed-copy behavior on macOS/Linux differs and still needs native compatibility testing. Individual image copying uses the native image clipboard.

## Keyboard shortcuts

| Action | Windows/Linux | macOS |
| --- | --- | --- |
| Show or hide Kopler | Ctrl+Shift+Space | Command+Shift+Space |
| Save a new item | Ctrl+Enter | Command+Enter |
| Open search and filters | Ctrl+F | Command+F |
| Copy the selected item while the Items region is focused | Ctrl+C | Command+C |
| Delete without confirmation | Ctrl+click Delete | Command+click Delete |
| Hide the main window | Escape | Escape |

Change the global shortcut in Settings if another application uses it.

### Tab navigation

When a tab is focused:

- **Left/Right** moves focus between tabs.
- **Home/End** focuses the first or last tab.
- **Enter/Space** selects the focused tab.

### Image viewer

| Action | Shortcut |
| --- | --- |
| Zoom | Ctrl/Command+scroll, or +/− |
| Fit the image | Ctrl/Command+0 |
| Show actual size | Ctrl/Command+1 |
| Close the viewer | Escape |

### Linux Wayland

The built-in global shortcut uses X11. On Wayland, configure a desktop shortcut to launch the installed executable with `--show`:

```sh
/absolute/path/to/kopler --show
```

Launching Kopler again activates its existing instance. The `--toggle` argument toggles visibility.

## Local encryption

Kopler keeps working as usual after an update. Encryption is off until you enable it.

1. For a backup before converting, open **Settings → Data → Open data folder**, quit Kopler and copy the whole folder somewhere secure. This copy is unencrypted.
2. Reopen Kopler and choose **Settings → Data → Enable encryption**. Leave enough free space for a second copy of your database.
3. Enter a password of at least 4 characters twice. A longer passphrase is harder to guess. Kopler saves pending edits and verifies an encrypted copy before switching over. Your existing projects, tasks, notes, images, drafts and preferences stay in place.
4. Save the recovery code separately, for example in a password manager. Anyone with this code and the data folder can read your notes.

Use **Settings → Data → Lock now** when stepping away. Hiding the window keeps Kopler unlocked. Windows also requests a lock when you lock your desktop. On macOS and Linux, lock Kopler manually.

By default, you enter your password after restarting. **Remember on this device** allows your signed-in desktop account to unlock Kopler automatically using the system credential store. Locking Kopler clears this choice. If the credential store is unavailable, leave the box unchecked.

If you forget the password, choose **Use recovery code** on the unlock screen and set a new password. If you still know the password, you can change it or replace a missing code under **Settings → Data**. Protect old copies of the key file as well. A previous code or password can still work with its corresponding key file.

**Keep both `kopler.sqlite3` and `kopler.keys.json`.** The recovery code cannot replace a missing key file. Losing both your password and recovery code can permanently lock you out. Earlier versions through 0.1.8 cannot open encrypted data.

## Backups and moving to another computer

Open **Settings → Data → Export JSON** to export saved notes, tasks, projects, and images. Transfer the file to another installation and use **Import JSON**.

Import merges new records, skips identical records, and rejects conflicting records without partially importing the file.

Exports do not include unfinished drafts, keyboard shortcuts, or window settings. Save important draft content before exporting.

For a full local backup, quit Kopler and copy its data directory. **Settings → Data → Open data folder** shows its location. Local content is stored in a SQLite database, including image attachments.

An encrypted backup must include the matching key file. For a schema backup called `kopler.pre-v….sqlite3`, preserve the matching `kopler.pre-v….keys.json` too. Restore both files together under their usual names in a separate folder with Kopler closed.

JSON exports are always unencrypted. Kopler asks for confirmation before exporting from an encrypted database. Enabling encryption leaves previous folders, backups and exports untouched.

### Choosing a different data folder

Open **Settings → Data → Choose folder…**, select a folder without existing Kopler data, and confirm **Move and restart**. Kopler saves pending changes, copies and verifies the complete database, then restarts using the new location. Notes, tasks, images, drafts, and preferences are retained. The original database remains as a backup.

The small `data-location.json` selection file and window geometry remain in Kopler's default application folder. Keep that configuration folder in place. If your chosen folder is on another drive, reconnect it before opening Kopler. An unavailable location shows recovery instead of creating an empty replacement database; **Try again** restarts Kopler and retries the location.

When `KOPLER_DATA_DIR` is set, that explicit environment override takes priority and the location button is disabled for the session.

## Privacy and updates

Kopler stores its content locally and requires no account. It has no cloud synchronization, advertising, telemetry, or AI-service connection. It reads the clipboard only when you paste or choose **Capture clipboard**; it does not monitor clipboard history.

Capturing, editing, and searching work offline.

When automatic update checks are enabled, Kopler checks GitHub as soon as the app is ready at startup and every six hours. If an update is found, a small dialog offers **Update now** or **Not now**. Postponing keeps the update available in Settings without repeating the prompt for that version during the session. Package-managed builds offer **Download update** instead. Disable automatic checks in Settings if you prefer.

To update manually, choose **Settings → Updates → Check for updates → Install and restart**. Kopler saves pending work and verifies the update package and its signed version before installation.

To try early builds, turn on **Settings → Updates → Include prereleases**. Prereleases may be unstable. This option is off by default and applies to manual checks too. If automatic checks are on, Kopler checks again when you change this setting. Otherwise, use **Check for updates**.

Kopler offers the newest eligible version and asks before installing. Turn the option off to return to stable updates. You keep your installed build until a newer stable version is available, including the final release of the version you are testing.

Windows/macOS installations and Linux AppImages support in-app updates. Linux DEB installations use the package download instead. Versions earlier than 0.1.2 require a one-time manual installation of a newer release to obtain the updater.

Optional local encryption protects the database on disk. It does not protect your clipboard, an unlocked app or old copies of your data. Use a password manager for credentials.

## Troubleshooting and known limitations

### The window closed, but Kopler is still running

Closing hides the app so it remains available through its shortcut or tray icon. Use **Settings → Quit Kopler** or the tray menu to exit completely.

### The global shortcut does not work

Another application may use the same shortcut. Change it in Settings. Wayland users should configure a desktop-managed shortcut as described above.

### Only text appears when I paste into Codex

Use separate text and image copies. Mixed clipboard handling depends on the receiving app; Kopler cannot require another app to import both formats.

### A save failed

Keep Kopler open and retain your draft. Check available disk space and access to the data directory, then retry. Failed saves retain the editor contents; Kopler waits for pending writes before hiding, quitting, or installing an update.

### Where are my notes stored?

Open **Settings → Data → Open data folder** to find the installation's data directory. Notes and images are stored locally in SQLite. Use JSON export for transferring saved content between installations.

### Does Kopler sync between computers?

No. Use export/import to transfer saved content.

### Does Kopler support reminders or recurring tasks?

Not currently. Tasks support completion and reopening, but do not have due dates, reminders, or recurrence.

### Does Kopler connect to Codex, Claude, or other AI services?

No. Kopler is an independent companion app. You can copy its contents into other applications, but it does not send prompts or make AI API calls.

### What is the current platform status?

Windows is the primary validated platform. Linux packages have automated build and X11 smoke checks. macOS packages are built and checked for both Intel and Apple Silicon, but native macOS interaction testing remains limited. Wayland desktop interaction still needs broader native validation.

Windows requires Microsoft Edge WebView2; the installer can provision it if needed. macOS packages require macOS 14 or newer.

Windows builds currently lack a publisher signature. macOS builds use ad-hoc signing and are not notarized. These are separate from Kopler's signed updater packages.

### How do I report a problem?

[Open a GitHub issue](https://github.com/ToolsLib/kopler/issues) and include:

- Your Kopler version and operating system.
- Steps to reproduce the problem.
- What you expected and what happened.
- Relevant error messages or screenshots.

Remove private note contents from screenshots and exports before attaching them.
