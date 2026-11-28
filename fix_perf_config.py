path = r'D:\XSTL\crates\xstl\src\config\legacy_config.rs'
with open(path, 'r') as f:
    lines = f.readlines()

# Find the first "impl Config {" line
insert_idx = None
for i, line in enumerate(lines):
    if line.strip() == "impl Config {" and insert_idx is None:
        insert_idx = i
        break

assert insert_idx is not None

# Insert Default impl before it
default_impl = '''impl Default for PerformanceConfig {
    fn default() -> Self {
        Self {
            compile_threads: 0,
            max_ram_percent: 80,
            batch_size: 100,
            batch_delay_ms: 500,
            psa_cache: true,
            cpu_throttle_percent: 0,
        }
    }
}

'''

lines.insert(insert_idx, default_impl)

with open(path, 'w') as f:
    f.writelines(lines)
print('Done')