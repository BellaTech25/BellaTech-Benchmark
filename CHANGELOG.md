# Changelog



All notable changes to BellaTech Benchmark will be documented in this file.



## [0.1.1] - 2026-12-26

### Added
- Interactive CPU topology and cache inspector.
- RAM module inspector with native SMBIOS detection.
- GPU inspector with Intel, NVIDIA and AMD architecture support.
- Direct3D, Vulkan, OpenCL and OpenGL capability detection.
- Experimental monitoring foundations: CPU, memory, history and frequency sampling.
- Internal privilege detection, UAC and native IPC foundations.

### Improved
- Multicore worker synchronization and error handling.
- Dynamic leaderboard layout and localization.
- Benchmark progress reporting.
- Backend compatibility with versions 0.1.0 and 0.1.1.

### Known limitations
- Advanced monitoring is not enabled in this release.
- NVIDIA and AMD detection require additional physical hardware validation.
- Existing alpha users must download this update manually.


## [0.1.0] — 2026-12-25



\*\*Christmas Public Alpha — Initial Public Release\*\*



### Added



\*\*Benchmark Engine\*\*

\- Native Rust x86-64 benchmark engine.

\- 64-bit integer performance tests.

\- FP32 and FP64 floating-point benchmarks.

\- AVX and FMA performance benchmarks.

\- Single-core and multi-core performance analysis.

\- Hybrid CPU topology detection.

\- Individual logical processor affinity.

\- Memory read and write bandwidth benchmarks.

\- Memory and cache latency analysis.

\- Configurable benchmark repetitions and statistical analysis.



\*\*BellaScore v1\*\*

\- Unified hardware performance scoring system.

\- Weighted overall performance score.

\- Individual benchmark category scores.

\- Local benchmark history and rankings.

\- JSON benchmark reports.



\*\*Cloud Infrastructure\*\*

\- Global leaderboard powered by Cloudflare Workers and D1.

\- Server-side benchmark report validation.

\- Automatic and manual score submission.

\- Pseudonymous installation identity.

\- Windows DPAPI credential protection.

\- Duplicate submission prevention.

\- API rate limiting.

\- Cloud data deletion controls.



\*\*User Interface\*\*

\- Native graphical interface powered by egui.

\- BellaTech dark visual theme.

\- English and Italian localization.

\- Live benchmark console and progress tracking.

\- Interactive performance score visualization.

\- Local and global leaderboard views.

\- Persistent application preferences.



\*\*Update Center\*\*

\- GitHub release detection.

\- Semantic version comparison.

\- Update availability notifications.

\- SHA-256 integrity verification utilities.

\- Ed25519 signature verification utilities.



\*\*Distribution\*\*

\- Portable Windows x64 executable.

\- Statically linked C runtime.

\- No installation or administrator privileges required.

\- Custom application icon and executable metadata.

\- Apache License 2.0.



### Quality Assurance



\- 19 automated tests passed.

\- Zero Clippy warnings.

\- No known dependency vulnerabilities reported by RustSec and npm audits.

\- Executable size: 18.15 MiB.



### Known Limitations



\- Windows 10 compatibility requires further testing.

\- GPU, storage and AI benchmarks are not yet implemented.

\- Automatic update installation is not yet available.

\- Prerelease update detection is not supported.

\- Advanced hardware telemetry is under development.

\- Automatic score submission and complete identity deletion require additional end-to-end testing.

\- The executable is not Authenticode-signed.

\- Privacy documentation and the legal basis for automatic score submission require further review.

\- Benchmark scores are preliminary and may change in future versions.



\---



Developed by \*\*BellaTech Web\*\*.



Born on Christmas Day, December 25, 2026.



https://bellatechweb.it


