path = r'D:\XSTL\crates\xstl\src\config\mod.rs'
with open(path, 'r') as f:
    lines = f.readlines()

new_lines = []
for line in lines:
    if 'pub mod graphics_config;' in line:
        new_lines.append('pub use crate::ui::graphics::GraphicsConfig;\n')
    elif 'pub use graphics_config::GraphicsConfig;' in line:
        continue  # skip this line
    else:
        new_lines.append(line)

with open(path, 'w') as f:
    f.writelines(new_lines)
print('Done')
print(''.join(new_lines))