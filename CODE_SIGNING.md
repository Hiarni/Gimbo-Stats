# Code signing policy

Gimbo Stats releases are currently **unsigned**. No SignPath subscription, Foundation approval or signing certificate is claimed by this policy. Unsigned releases must continue to be described as unsigned.

## Release signature (in use since 3.5.1)

Independent of Authenticode, every release is signed with the Gimbo release key (ECDSA P-256, one key for all Gimbo apps, kept only on the maintainer's PC). The signature covers `"<package name>\n<sha256>"` of each package and stands in a hidden `<!-- gimbo-signature … -->` block at the end of the release notes. The built-in updater installs a package only when that signature matches the public key compiled into the sensor helper and GitHub's SHA-256 of the download. A release is created as a draft by CI and published only after it has been signed. This does not remove the SmartScreen warning.

## Intended signing process

If code signing is approved and configured, only Gimbo Stats binaries built from the reviewed source in [Hiarni/Gimbo-Stats](https://github.com/Hiarni/Gimbo-Stats) will be submitted. The source commit, CI run and artifact digest must be recorded for each request. A successful CI build alone is not permission to sign or publish a release.

The maintainer, [Hiarni](https://github.com/Hiarni), is responsible for this project's source and build scripts. Contributions from other people require maintainer review. Before enabling signing, repository and signing-service accounts must use multi-factor authentication, and author, reviewer and release approver roles must be configured. Each signing request requires explicit approval by a designated project approver; no workflow currently submits signing requests automatically.

## Team and roles

| Role | Members | Responsibility |
|---|---|---|
| Author (committer) | [Hiarni](https://github.com/Hiarni) | May change the source and build scripts. |
| Reviewer | [Hiarni](https://github.com/Hiarni) | Reviews every change from non-committers (pull requests from forks) before it is merged, including build scripts and CI configuration. |
| Approver | [Hiarni](https://github.com/Hiarni) | Approves each release and each signing request. |

All members use multi-factor authentication on GitHub, and will on the signing service.

Sign only our own main executable and optional sensor-helper executable. Upstream DLLs must retain their original provenance and licences; they are not submitted as binaries maintained by this project. The policy also preserves the MIT attribution to husodrn46/windows-stats and mgvs/winstats, from which Gimbo Stats was developed. Eligibility of this derivative project must be confirmed with the signing provider rather than assumed.

Before any signed release is published, verify the product name, version, signature, timestamp, license notices and installed/uninstalled behavior. Do not replace an existing release asset silently. Identify the signed build and its checksum separately from unsigned builds.

## Privacy policy

Gimbo Stats does not send telemetry. It reads local system counters and renders them locally. It makes only these internet connections, each of them optional:

- **Program updates:** once a day it asks GitHub (api.github.com) for the latest release of Gimbo Stats (Settings > Updates and info, on by default). A newer version is downloaded from github.com and installed automatically unless that option is turned off; the download is checked against the release signature and the SHA-256 checksum GitHub publishes before anything is unpacked.
- **Sensor library:** only when the user clicks "Check for updates" in Settings > Measuring and sensors does the sensor helper ask nuget.org for a newer LibreHardwareMonitorLib; an update is installed only after a second click, every package is checked against the SHA-512 nuget.org publishes, the helper is tested with the new files, and the previous files are restored when that fails.
- **External IP address:** while the network window is open, it asks Cloudflare (https://1.1.1.1/cdn-cgi/trace) for the address the internet sees: when the window opens, after a change of network, and otherwise at most every 5 minutes (Settings > Detail windows > "Show external IP", on by default).

No personal data, settings or measurements are sent; GitHub, nuget.org and Cloudflare see the request itself (the IP address and the user agent "Gimbo Stats" or "GimboStats").

Optional network latency measurement is disabled by default. When configured, it sends ICMP requests to the selected destination only while the network window is open. Advanced sensors use a local LibreHardwareMonitor helper that runs with the rights of Gimbo Stats and never asks for elevation itself. PawnIO-backed readings are only available when Gimbo Stats runs elevated, which it asks Windows for at start while "Run as administrator" (Settings > General) is on, as it is by default; the user can decline or turn it off. Starting with Windows then goes through a logon task in Task Scheduler. The application does not install a driver automatically. These upstream components retain their own licences, listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

GitHub hosts the source, releases and issue reports; its own privacy policy applies when users visit GitHub or voluntarily submit information. No signing service currently receives artifacts or data from the application.
