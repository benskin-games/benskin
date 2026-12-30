//! The processor and the RAM of this computer, for the log.

/// Such as `Fast One, 8 threads, 15.4 GB of RAM`. Only Linux and Android write it in a file.
pub(super) fn describe() -> Option<String> {
    let file = |path| std::fs::read_to_string(path).ok();
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    in_words(&file("/proc/cpuinfo")?, &file("/proc/meminfo")?, threads)
}

fn in_words(processors: &str, memory: &str, threads: usize) -> Option<String> {
    let name = processors.lines().find(|line| line.starts_with("model name"));
    let name = name.and_then(|line| line.split_once(':')).map_or("unknown", |(_, name)| name);
    let ram = memory.lines().find_map(|line| line.strip_prefix("MemTotal:"))?;
    let kibibytes: f64 = ram.trim().strip_suffix("kB")?.trim().parse().ok()?;
    let gigabytes = kibibytes * 1_024.0 / 1e9;
    Some(format!("{}, {threads} threads, {gigabytes:.1} GB of RAM", name.trim()))
}

/// How fast the fastest core runs now, in GHz. A computer that saves power, or is hot, slows its cores
/// down, and then everything takes longer. Only Linux and Android write it in a file.
pub(super) fn clock_ghz() -> Option<f32> {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let clock = |core: usize| {
        let file = format!("/sys/devices/system/cpu/cpu{core}/cpufreq/scaling_cur_freq");
        std::fs::read_to_string(file).ok()?.trim().parse().ok()
    };
    let kilohertz: f32 = (0..cores).filter_map(clock).reduce(f32::max)?;
    Some(kilohertz / 1e6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_processor_and_all_ram_are_named() {
        let processors = "processor\t: 0\nmodel name\t: Fast One\n\nmodel name\t: Fast Two\n";
        let memory = "MemTotal:       16000000 kB\nMemFree: 204800 kB\n";
        let words = in_words(processors, memory, 8);
        assert_eq!(words.as_deref(), Some("Fast One, 8 threads, 16.4 GB of RAM"));
        assert_eq!(in_words(processors, "", 8), None);
    }
}
