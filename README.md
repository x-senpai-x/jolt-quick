# Observations

Works as expected for `n=50`, `n=100`, and `n=1000`.

## Performance Results

### n=50
**Execution Time:** 0.4s

```
2025-12-02T18:21:07.127058Z  INFO jolt_core::zkvm::prover: 1142 raw RISC-V instructions + 561 virtual instructions = 1703 total cycles
2025-12-02T18:21:07.702525Z  INFO jolt_core::zkvm::prover: Proved in 0.6s (3.0 kHz / padded 3.6 kHz)
```

### n=1000

```
2025-12-02T18:22:40.758067Z  INFO jolt_core::zkvm::prover: 9323 raw RISC-V instructions + 1638 virtual instructions = 10961 total cycles
2025-12-02T18:22:42.072288Z  INFO jolt_core::zkvm::prover: Proved in 1.3s (8.3 kHz / padded 12.5 kHz)
```

### n=100,000 1 million cycles 

```
2025-12-02T18:24:47.257950Z  INFO JoltProverPreprocessing::gen: dory_pcs::setup: Loaded setup for max_log_n=24
2025-12-02T18:24:48.141482Z  INFO jolt_core::zkvm::prover: 900329 raw RISC-V instructions + 100646 virtual instructions = 1000975 total cycles
2025-12-02T18:24:48.143863Z  INFO jolt_core::zkvm::prover: bytecode size: 2048
thread '<unnamed>' panicked at /Users/utsavsharma/.cargo/git/checkouts/jolt-bc4943ecdf5f6930/373e750/jolt-core/src/poly/commitment/dory/commitment_scheme.rs:247:47:
range end index 8192 out of range for slice of length 4096
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

**Issue:** Panic occurs due to index out of range error.

**Solution:** Changing the `max_trace_length` removes the panic. 

10 million cycles
2025-12-02T18:45:51.114982Z  INFO Program::build: jolt_core::host::program: 
env CARGO_ENCODED_RUSTFLAGS=$'-C\x1flink-arg=-T/tmp/jolt-guest-linkers/guest.ld\x1f-C\x1fpasses=lower-atomic\x1f-C\x1fpanic=abort\x1f-C\x1fdebuginfo=0\x1f-C\x1fstrip=symbols\x1f-C\x1fopt-level=3\x1f--cfg\x1fgetrandom_backend="custom"' JOLT_FUNC_NAME=fib CC_riscv64imac-unknown-none-elf='' CFLAGS_riscv64imac-unknown-none-elf='' cargo build --release --features guest -p guest --target-dir /tmp/jolt-guest-targets/guest-fib --target riscv64imac-unknown-none-elf
2025-12-02T18:45:52.075637Z  INFO Program::build: jolt_core::host::program: Built guest binary: /tmp/jolt-guest-targets/guest-fib/riscv64imac-unknown-none-elf/release/guest
2025-12-02T18:45:52.076043Z  INFO JoltProverPreprocessing::gen: dory_pcs: Setup not found on disk, generating new setup for max_log_n=32
2025-12-02T18:46:16.765101Z  INFO JoltProverPreprocessing::gen: dory_pcs::setup: Saving setup to /Users/utsavsharma/Library/Caches/dory/dory_32.urs
2025-12-02T18:46:16.990061Z  INFO JoltProverPreprocessing::gen: dory_pcs::setup: Successfully saved setup to disk
2025-12-02T18:46:30.202584Z  INFO jolt_core::zkvm::prover: 9000329 raw RISC-V instructions + 1000646 virtual instructions = 10000975 total cycles
2025-12-02T18:46:30.380456Z  INFO jolt_core::zkvm::prover: bytecode size: 2048
2025-12-02T18:46:53.338899Z  INFO prove_stage1: jolt_core::zkvm::prover: Stage 1 proving
2025-12-02T18:46:59.190745Z  INFO prove_stage2: jolt_core::zkvm::prover: Stage 2 proving
2025-12-02T18:47:00.903126Z  INFO prove_stage3: jolt_core::zkvm::prover: Stage 3 proving
2025-12-02T18:47:05.639398Z  INFO prove_stage4: jolt_core::zkvm::prover: Stage 4 proving
2025-12-02T18:47:13.444117Z  INFO prove_stage5: jolt_core::zkvm::prover: Stage 5 proving
2025-12-02T18:47:26.209337Z  INFO prove_stage6: jolt_core::zkvm::prover: Stage 6 proving
2025-12-02T18:47:52.852806Z  INFO jolt_core::zkvm::prover: Stage 7 proving
2025-12-02T18:48:32.308528Z  INFO jolt_core::zkvm::prover: Proved in 121.9s (82.0 kHz / padded 137.6 kHz)
2025-12-02T18:48:32.424208Z  INFO quickStart: output: 123785022675589311052109717904557544635
2025-12-02T18:48:32.424239Z  INFO quickStart: valid: true


100 million cycles
2025-12-02T19:15:03.585501Z  INFO Program::build: jolt_core::host::program: Built guest binary: /tmp/jolt-guest-targets/guest-fib/riscv64imac-unknown-none-elf/release/guest
2025-12-02T19:15:03.586240Z  INFO JoltProverPreprocessing::gen: dory_pcs::setup: Looking for saved setup at /Users/utsavsharma/Library/Caches/dory/dory_35.urs
2025-12-02T19:16:09.512755Z  INFO JoltProverPreprocessing::gen: dory_pcs::setup: Loaded setup for max_log_n=35
2025-12-02T19:17:06.545010Z  INFO jolt_core::zkvm::prover: 90000334 raw RISC-V instructions + 10000653 virtual instructions = 100000987 total cycles
2025-12-02T19:17:10.150820Z  INFO jolt_core::zkvm::prover: bytecode size: 2048
2025-12-02T19:19:42.548847Z  INFO prove_stage1: jolt_core::zkvm::prover: Stage 1 proving
2025-12-02T19:27:45.994871Z  INFO prove_stage2: jolt_core::zkvm::prover: Stage 2 proving
2025-12-02T19:28:37.946527Z  INFO prove_stage3: jolt_core::zkvm::prover: Stage 3 proving
2025-12-02T19:30:15.490136Z  INFO prove_stage4: jolt_core::zkvm::prover: Stage 4 proving
2025-12-02T19:35:48.031499Z  INFO prove_stage5: jolt_core::zkvm::prover: Stage 5 proving
2025-12-02T19:48:25.000434Z  INFO prove_stage6: jolt_core::zkvm::prover: Stage 6 proving
2025-12-02T19:57:32.752919Z  INFO jolt_core::zkvm::prover: Stage 7 proving
2025-12-02T20:02:55.675411Z  INFO jolt_core::zkvm::prover: Proved in 2745.5s (36.4 kHz / padded 48.9 kHz)
2025-12-02T20:02:55.924757Z  INFO quickStart: output: 138308911592837192757280989263455193915
2025-12-02T20:02:55.925158Z  INFO quickStart: valid: true