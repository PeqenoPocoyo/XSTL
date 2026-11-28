path = r'D:\XSTL\crates\xstl\src\config\game_profile.rs'
with open(path, 'r') as f:
    content = f.read()
if 'use crate::config::injection::GameInjectionConfig' not in content:
    content = content.replace(
        'use crate::ui::graphics::GraphicsConfig;',
        'use crate::ui::graphics::GraphicsConfig;\nuse crate::config::injection::GameInjectionConfig;'
    )
    with open(path, 'w') as f:
        f.write(content)
    print('Done')
else:
    print('Already present')