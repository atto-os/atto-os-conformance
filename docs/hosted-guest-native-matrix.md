# Qualify TenantVM behavior across hosted, guest and hardware targets

Draft for review · [AttoOS design proposal](https://github.com/atto-os/.github/pull/5)

Run a common AOT workload with two actors, distinct private markers and one delegated message. Preserve successful controls alongside denials so a disabled service cannot pass isolation tests.

| Gate | Setup | Observable result |
| --- | --- | --- |
| H1 | Two compartments in one Linux process | Own marker readable, peer read denied, no peer data returned |
| H2 | One logical VM in two processes | Shared quota enforced, survivor keeps only its grants after peer death |
| G1 | Independent kernel booted under KVM | Timer preempts a guest turn and another domain completes |
| G2 | Revoke during VirtIO request | No late delivery to a recycled generation, buffer released once |
| N1 | Boot on named hardware | Repeat G1 with a physical timer and record fault scope |
| N2 | Device reset and DMA teardown | No access to reclaimed pages after acknowledged teardown |

## Receipt

For every gate record source tree, kernel image and AOT artifact hashes, toolchain, CPU and board or VMM, isolation mechanism, worker count, executed assertions, trace and outcome. Run both single and multiple workers where supported. Report PASS only with nonzero executed checks and matching effects, FAIL for a mismatch, UNSUPPORTED for an absent mechanism and NOT_EXECUTED for missing execution evidence.

Keep simulation, KVM and physical results separate. Compare security decisions and recovery effects across targets. Report latency distributions separately from correctness and hardware timing bounds.
