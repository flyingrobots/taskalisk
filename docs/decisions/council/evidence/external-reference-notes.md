# External reference notes

These primary sources were read on 2026-11-28 in America/Los_Angeles. They support narrow background claims and do not prove the reviewed repository implements any policy.

- GitHub Docs, “REST API endpoints for issues,” https://docs.github.com/en/rest/issues/issues — the update-issue schema defines `milestone` as a single nullable number/string identifier, supporting the packet's previously unverified singular native milestone association. The v1 choice does not depend on this limit.
- GitHub Docs, “Secure use reference,” https://docs.github.com/en/actions/reference/security/secure-use — supports least-privilege workflow credentials, immutable action pinning and the need to avoid executing untrusted code in privileged workflow contexts.
- GitHub Docs, “Dependency caching reference,” https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching — supports treating cache trust/access separately from the name of a cache key and warns against trusting artifacts produced in a lower-trust context.

The exact Taskalisk policy is chosen in the adopted rulings. No platform-limit or build-performance assertion is promoted to a measurement by these references.
