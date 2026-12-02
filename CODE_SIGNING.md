# Code signing policy

Windows Stats releases are currently **unsigned**. No SignPath subscription, Foundation approval or signing certificate is claimed by this policy. Unsigned releases must continue to be described as unsigned.

## Intended signing process

If code signing is approved and configured, only Windows Stats binaries built from the reviewed source in [Hiarni/Windows-Stats](https://github.com/Hiarni/Windows-Stats) will be submitted. The source commit, CI run and artifact digest must be recorded for each request. A successful CI build alone is not permission to sign or publish a release.

The maintainer, [Hiarni](https://github.com/Hiarni), is responsible for this project's source and build scripts. Contributions from other people require maintainer review. Before enabling signing, repository and signing-service accounts must use multi-factor authentication, and author, reviewer and release approver roles must be configured. Each signing request requires explicit approval by a designated project approver; no workflow currently submits signing requests automatically.

## Team and roles

| Role | Members | Responsibility |
|---|---|---|
| Author (committer) | [Hiarni](https://github.com/Hiarni) | May change the source and build scripts. |
| Reviewer | [Hiarni](https://github.com/Hiarni) | Reviews every change from non-committers (pull requests from forks) before it is merged, including build scripts and CI configuration. |
| Approver | [Hiarni](https://github.com/Hiarni) | Approves each release and each signing request. |

All members use multi-factor authentication on GitHub, and will on the signing service.

Sign only our own main executable and optional sensor-helper executable. Upstream DLLs must retain their original provenance and licences; they are not submitted as binaries maintained by this project. The policy also preserves the MIT attribution to husodrn46/windows-stats and mgvs/winstats, from which Windows Stats was developed. Eligibility of this derivative project must be confirmed with the signing provider rather than assumed.

Before any signed release is published, verify the product name, version, signature, timestamp, license notices and installed/uninstalled behavior. Do not replace an existing release asset silently. Identify the signed build and its checksum separately from unsigned builds.

## Privacy policy

Windows Stats does not send telemetry and makes no internet connection of its own. It reads local system counters and renders them locally. It has no update check of its own and no automatic download. Only when the user clicks "Check for updates" in Settings > Sensors does the sensor helper ask nuget.org for a newer LibreHardwareMonitorLib; an update is installed only after a second click, every package is checked against the SHA-512 nuget.org publishes, the helper is tested with the new files, and the previous files are restored when that fails.

Optional network latency measurement is disabled by default. When configured, it sends ICMP requests to the selected destination only while the network panel is open. Advanced sensors use a local LibreHardwareMonitor helper that runs with the rights of Windows Stats and never asks for elevation itself. PawnIO-backed readings are only available when Windows Stats runs elevated, which it asks Windows for only when the user turns on "Run as administrator" (Settings > General); starting with Windows then goes through a logon task in Task Scheduler. The application does not install a driver automatically. These upstream components retain their own licences, listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

GitHub hosts the source, releases and issue reports; its own privacy policy applies when users visit GitHub or voluntarily submit information. No signing service currently receives artifacts or data from the application.
