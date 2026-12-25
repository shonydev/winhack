# Windows shell recovery plan

This document defines requirements for a future, opt-in shell installer. No installer or registry mutation is included in the current preview build.

## Non-negotiable safeguards

1. Keep the Windows installation's `explorer.exe` untouched.
2. Record the original per-user shell policy value and its registry type before changing anything.
3. Validate the Winhack executable path and launch it successfully before offering activation.
4. Provide a restore operation that does not depend on the Winhack UI.
5. Never activate shell replacement from the first-run experience or CI.
6. Keep a documented route to start Explorer manually from Task Manager (Ctrl+Shift+Esc → Run new task → `explorer.exe`).

## Windows 10 Pro integration

Microsoft documents a per-user policy named **Custom User Interface** (`CustomShell`) for Windows 10 Pro, distinct from the managed **Shell Launcher** feature. The policy maps to User Configuration → System and the registry location `HKCU\Software\Microsoft\Windows\CurrentVersion\Policies\System`. Microsoft lists support for Windows 10 version 2004 with KB5005101 and later supported releases. We must check the exact Windows build before offering activation.

The Shell Launcher feature itself is not supported on Windows 10 Pro; it is listed for Enterprise, Education and IoT Enterprise editions. Winhack must not attempt to enable Shell Launcher on Pro.

Before implementing the installer, validate the Custom User Interface policy on a disposable Windows 10 Pro VM, including sign-in, app crash, logoff, reboot and policy removal. Do not assume that writing a similarly named registry value is sufficient without testing the supported policy behavior.

## Rollback requirements

- Restore the exact previous per-user policy value and registry type, or remove only the value created by Winhack if none existed before.
- Leave machine-wide Winlogon configuration unchanged.
- Verify that Explorer can be started manually.
- Keep a recovery command/script outside the app installation directory.
- If Winhack exits unexpectedly, provide a watchdog or a clear manual fallback.
- Do not claim shell replacement is supported until install, sign-in, crash, and rollback tests pass.
