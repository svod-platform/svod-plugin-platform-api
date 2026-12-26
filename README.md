# svod-plugin-platform-api

Implemented behind the platform port. Kernel compatibility is declared in the manifest
(`PluginManifest`) and checked at startup, not in production.

Place this crate next to `svod-kernel` in `svod/`. All modules must use the same copy of the kernel.
