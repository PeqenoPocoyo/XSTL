path = r'D:\XSTL\crates\xstl\src\config\mod.rs'
with open(path, 'r') as f:
    content = f.read()

content = content.replace(
    'pub mod graphics_config;\npub use graphics_config::GraphicsConfig;',
    'pub use crate::ui::graphics::GraphicsConfig;'
)

with open(path, 'w') as f:
    f.write(content)
print('Done')
print(content)