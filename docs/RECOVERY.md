# Windows shell recovery plan

This document defines requirements for a future, opt-in shell installer. No installer or registry mutation is included in the current preview build.

## Non-negotiable safeguards

1. Keep the Windows installation's `explorer.exe` untouched.
2. Record the original shell configuration before changing anything.
3. Validate the Winhack executable path and launch it successfully before offering activation.
4. Provide a restore operation that does not depend on the Winhack UI.
5. Never activate shell replacement from the first-run experience or CI.
6. Keep a documented route to start Explorer manually from Task Manager (Ctrl+Shift+Esc → Run new task → `explorer.exe`).

## Activation design

Windows 10 Pro does not include the managed Shell Launcher feature available on selected Enterprise/IoT editions. A future installer must therefore use a carefully scoped, per-user approach only after the exact Windows 10 behavior has been validated on a disposable test account or VM. It must not overwrite machine-wide Winlogon values.

## Rollback requirements

- Restore the exact previous value and registry type.
- Verify that Explorer can be started manually.
- Keep a recovery command/script outside the app installation directory.
- If Winhack exits unexpectedly, provide a watchdog or a clear manual fallback.
- Do not claim shell replacement is supported until install, sign-in, crash, and rollback tests pass.
