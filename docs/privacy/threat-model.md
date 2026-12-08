# Threat model (lightweight)

| Threat                                                     | Mitigation                                                                                                   |
| ---------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Malicious/compromised dependency exfiltrates data          | Few deps, Dependabot, network crates banned outside telemetry, CSP blocks webview egress                     |
| Webview XSS reaches OS                                     | No remote content, strict CSP, minimal capabilities                                                          |
| Someone with laptop access reads history                   | Only 48 h of counts/categories exist; wipe button; (roadmap) OS keychain-encrypted DB                        |
| Telemetry re-identifies a user                             | Buckets, no IDs, no timestamps, daily granularity; review new fields for uniqueness                          |
| An AI agent adds a "helpful" feature that collects content | CLAUDE.md non-negotiables, `privacy-guardian` agent, `privacy-check.sh` in CI, CODEOWNERS on sensitive paths |
| Logs leak activity                                         | No logging of activity data; reviewers check `println!`/`console.log`                                        |
