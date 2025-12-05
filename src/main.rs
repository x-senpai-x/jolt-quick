use tracing::info;

pub fn main() {
    tracing_subscriber::fmt::init();

    let target_dir = "/tmp/jolt-guest-targets";
    let mut program = guest::compile_fib(target_dir);

    let prover_preprocessing = guest::preprocess_prover_fib(&mut program);
    let verifier_preprocessing = guest::verifier_preprocessing_from_prover_fib(&prover_preprocessing);

    let prove_fib = guest::build_prover_fib(program, prover_preprocessing);
    let verify_fib = guest::build_verifier_fib(verifier_preprocessing);
    let (output, proof, io_device) = prove_fib(10);
    let is_valid = verify_fib(10, output, io_device.panic, proof);

    info!("output: {output}");
    info!("valid: {is_valid}");
}
