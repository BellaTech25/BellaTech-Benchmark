use bellatech_benchmark::hardware::{cache, cpu::CpuInfo, cpu_details::CpuDetails, topology};
fn main() {
    let caches = cache::detect().expect("Native cache detection failed");
    let report = serde_json::json!({"cpu":CpuInfo::detect(),"details":CpuDetails::detect(),"topology":topology::detect(),"cache_summary":cache::summarize(&caches),"native_caches":caches});
    println!(
        "{}",
        serde_json::to_string_pretty(&report).expect("Hardware serialization failed")
    );
}
