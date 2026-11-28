path = r'D:\XSTL\crates\xstl\src\config\mod.rs'
with open(path, 'rb') as f:
    data = f.read()

old = b'pub mod graphics_config;\r\npub use graphics_config::GraphicsConfig;'
new = b'pub use crate::ui::graphics::GraphicsConfig;'

if old in data:
    data = data.replace(old, new)
    with open(path, 'wb') as f:
        f.write(data)
    print('Fixed!')
else:
    print('Pattern not found')
    # Show what's there
    print(repr(data[data.find(b'graphics_config'):data.find(b'graphics_config')+60]))