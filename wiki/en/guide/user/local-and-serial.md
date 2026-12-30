# Local Shells and WSL

Local Terminal is provided by the built-in `local-terminal` plugin and can be toggled in **Plugins** (restart when prompted). Local shell tabs share the same split-pane layout, themes, Quick Search, and session recording features as SSH sessions.

## Auto-Discovery & Sidebar Controls

When `local-terminal` is enabled, the **Local** section in the left sidebar automatically discovers available shells:
- **Windows**: PowerShell 7 (`pwsh.exe`), Windows PowerShell (`powershell.exe`), Command Prompt (`cmd.exe`), Git Bash, and all installed WSL distributions (automatically filtering internal Docker Desktop data distros).
- **Linux / macOS**: `zsh`, `bash`, and POSIX `/bin/sh`.

The icon toolbar on the right of the **Local** header provides:
- **New (`+`)**: Create a custom local shell profile.
- **Rescan (spinning refresh icon)**: Re-detect newly installed shells or WSL distros on demand.
- **Show / Hide Hidden Items**: Restore previously hidden auto-detected entries.

## Custom Local Profiles

When adding or editing a profile, you can configure its display name, executable path, arguments, **starting working directory**, icon/color, and **custom environment variables**. Both the starting directory and custom environment variables are injected directly into the spawned PTY (ConPTY / Unix PTY); take care when overriding system variables such as `PATH`, `HOME`, or `USERPROFILE`.

## Integration with SFTP Local Pane

Right-clicking any file, folder, or blank area in the SFTP local pane and hovering **Open Terminal Here ▸** expands a flyout menu listing all enabled local shells, launching the selected shell directly in that folder.
