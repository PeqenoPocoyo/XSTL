path = r'D:\XSTL\crates\xstl\src\config\legacy_config.rs'
with open(path, 'r') as f:
    content = f.read()

old = "            mouse_sensitivity: 1.0,\n        }"
new = "            mouse_sensitivity: 1.0,\n            performance: PerformanceConfig::default(),\n        }"
assert old in content, "pattern not found"
content = content.replace(old, new)

with open(path, 'w') as f:
    f.write(content)
print('Done')