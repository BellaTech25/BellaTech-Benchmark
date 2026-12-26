use bellatech_benchmark::hardware::smbios;
fn main() {
    let table = smbios::detect().expect("SMBIOS detection failed");
    println!(
        "SMBIOS {}.{} | DMI revision {} | Records: {}",
        table.major,
        table.minor,
        table.revision,
        table.records.len()
    );
    for record in &table.records {
        println!(
            "Type {:3} | Handle 0x{:04X} | Length {:3} | Strings {}",
            record.kind,
            record.handle,
            record.formatted.len(),
            record.strings.len()
        );
    }
}
