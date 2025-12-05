use tracing::info;

pub fn main() {
    tracing_subscriber::fmt::init();
    let program_summary = guest::analyze_fib(90000000);
    let trace_len = program_summary.trace_len();
    let bytecode= program_summary.bytecode.len();
    let output = program_summary.io_device.outputs;
    info!("Trace Length: {}", trace_len);
    info!("Bytecode Size: {}", bytecode);
    info!("Fibonacci Output: {:?}", output);
}
