path = r'D:\XSTL\crates\xstl\src\ui\graphics.rs'
with open(path, 'r') as f:
    content = f.read()

# Replace the local GameInjectionConfig reference in to_injection_config
# to use crate::config::injection::GameInjectionConfig
# First, find the to_injection_config method and replace its return type
content = content.replace(
    '    pub fn to_injection_config(&self) -> GameInjectionConfig {',
    '    pub fn to_injection_config(&self) -> crate::config::injection::GameInjectionConfig {'
)

# Now replace the GameInjectionConfig construction inside to_injection_config
# to use the full path
content = content.replace(
    '        GameInjectionConfig {',
    '        crate::config::injection::GameInjectionConfig {'
)

with open(path, 'w') as f:
    f.write(content)
print('Done')