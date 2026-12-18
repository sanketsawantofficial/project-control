# Phone app conventions

- Kotlin; shared code in `phone/shared` (commonMain), Android-only code in `androidMain` or `androidApp`; Android 6 (API 23) and newer; crypto from the system's own libraries, never our own.
