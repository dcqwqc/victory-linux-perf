# Page-table updates hold the card

Measured 3 Dec 2026 on the reference box (RX 6900 XT, kernel 7.3 zen, Mesa 26.3.1 with `patches/mesa.patch`), camera sweep, Series S profile. Status: cause found, not fixed.

## Findings in short

- The graphics hardware is idle 14.7 ms of a ~45 ms frame. For 8.4 ms of that the next job is already queued in the kernel and held there. [fact]
- A held job waits for a fence on the SDMA rings, where the kernel runs page-table updates for the process. [fact]
- The updates come from the unified-memory mirror in `patches/mesa.patch`: one `AMDGPU_VA_OP_REPLACE` for every range the title remaps, about 870,000 a run, 190 a frame. [fact]
- The kernel makes two jobs of each replace and orders them so that the next graphics job waits for both, and both wait for the graphics jobs before them. [fact, from the kernel source]
- No change in RADV or vkd3d-proton removes that. The choices left are a kernel parameter, a kernel patch, or a redesign of how the runtime shows the title's memory to the card. [deduction]

That removing the updates gives the 8.4 ms back is not shown yet: it needs one of the changes below and an A/B.

## How it was found

The timeline (`VICTORY_TIMELINE`) follows a frame's chain back through whoever ended each wait. With the title's own fence watch counted as a wait, the chain runs through the relay thread, the card and the submit thread, and shows a row "sent, the card not started yet" of 2.2-3.8 ms a frame: the time from `ExecuteCommandLists` returning to the card's first timestamp, for submissions that found the card idle.

Kernel tracing (bpftrace on the `gpu_scheduler` tracepoints, one camera sweep each, about 206 s and 4,600 frames) then gave:

| Question | Trace | Result |
|---|---|---|
| Who queues graphics jobs? | `tools/job-trace.bt` | Only vkd3d-proton's `vkd3d_queue` thread: 222,058 jobs |
| Does the kernel start a job at once when the ring is empty? | `tools/job-trace.bt` | Median 9 µs, 99th percentile 15.7 ms, 12.85 s in total |
| What does a held graphics job wait for? | `tools/dep-trace.bt` | Fences of the SDMA rings. Ring empty: 1,713 holds, 13.7 s. Jobs queued: 23,502 holds, 39.5 s |
| What do the page-table jobs wait for? | `tools/va-trace.bt` | Fences of the graphics ring: 125 s in total |
| Where do the page-table jobs come from? | `tools/va-trace.bt` | `amdgpu_gem_va_ioctl`: 562,000 replaces from `victory-submit`, 307,000 from `vkd3d_queue`; about 2 million SDMA jobs |
| How long is the hardware idle with a job queued? | `tools/job-trace.bt` | 38.5 s, 8.4 ms a frame, most of it in gaps of 4-32 ms |

The driver's counter agrees with the replace count: `radv/amdgpu: unified memory on the card` reports 828,842 ranges written in a run, 55,759 already there, 212,375 unmaps left as they were.

A side finding: `vkd3d_queue` sits 24 % of the run in `amdgpu_ctx_wait_prev_fence`, the kernel's limit of 32 jobs in flight for a context (`amdgpu.sched_jobs`). The card is busy then, so it is a throttle, not idle time.

## Why a replace holds the card

The title maps pages of its physical pools at addresses of its choice (`XMemMapPhysicalPages`), and remaps them at about 6,000 pages a second. Its allocator hands out scattered pages, so a range that is contiguous both in the title's space and in the pool is 1.3-1.5 pages of 64 KiB on average. The mirror shows every such range to the card before the next submission (`radv_amdgpu_um_show`), with one replace each. Ranges that are already shown are skipped and adjacent ranges of one buffer are merged; hiding pages until something asks for them is `VICTORY_LAZY_CARD`, which is broken because the card reads pages nothing announces.

In the kernel (`amdgpu_vm.c`, `amdgpu_gem.c`, `amdgpu_cs.c`):

1. `amdgpu_vm_bo_clear_mappings` puts every mapping a replace covers on the list of freed mappings.
2. `amdgpu_vm_clear_freed` makes an SDMA job for each that zeroes its page-table entries. Before unmapping it waits for every job of the process in flight (`AMDGPU_SYNC_EQ_OWNER` on the root page directory's reservation).
3. `amdgpu_vm_bo_update` makes a second job that writes the new entries.
4. Both jobs go through one queue (`vm->delayed`), in order, so the second waits for the first.
5. In the ioctl the first job's fence becomes `vm->last_update`, and every command submission waits for `vm->last_update`.

So a graphics job submitted after a replace cannot be handed to the hardware before the graphics jobs ahead of it have finished and the page-table jobs between have run, two at a time (`amdgpu.sched_hw_submission=2`), about 35 µs each. A burst of some hundred replaces leaves the card idle for several milliseconds.

`AMDGPU_VM_DELAY_UPDATE` on the replace moves the same jobs into the submit ioctl, in the same queue and order. `amdgpu.vm_update_mode` (updates by the CPU) makes the ioctl itself wait for the jobs in flight.

## What could fix it

| | What | Cost | Open |
|---|---|---|---|
| Boot parameter | `amdgpu.sched_hw_submission=8`: more page-table jobs on the hardware at once | A reboot | Whether the bursts get shorter |
| Kernel patch | On a replace, do not zero entries the new mapping overwrites and do not wait for the jobs in flight for them | A patched `amdgpu` module; local to one machine | Halves the jobs and ends the ordering; measures how much of the 8.4 ms comes back |
| Runtime redesign | The card's and the CPU's view of the title's space stay on one backing; a remapped page's content is copied (about 390 MB/s) instead of its page-table entries re-pointed | Large: pages mapped twice, content that outlives an unmap, races with the card | Removes the page-table updates and the `mmap` churn for every user |

## Reproduce

```sh
sudo bpftrace tools/dep-trace.bt <pid of the game process>   # what graphics jobs wait for
sudo bpftrace tools/va-trace.bt  <pid>                        # where page-table jobs come from
sudo bpftrace tools/job-trace.bt <pid> > jobs.log             # a line per job: queued, run, done
```

Each prints its maps when interrupted (Ctrl-C) after the run. User-space return probes on the driver's library in the game process are best avoided: the one run that had them died at start.
