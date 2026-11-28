path = r'D:\XSTL\crates\xstl\src\ui\graphics.rs'
with open(path, 'r') as f:
    content = f.read()

# Add the missing fields before the closing brace of GameInjectionConfig
old = '''            frame_gen_enabled: self.frame_generation.enabled,
            texture_quality: format!("{:?}", self.texture_quality),
            shadow_quality: format!("{:?}", self.shadow_quality),
        }'''
new = '''            frame_gen_enabled: self.frame_generation.enabled,
            texture_quality: format!("{:?}", self.texture_quality),
            shadow_quality: format!("{:?}", self.shadow_quality),
            preload_textures: true,
            preload_shaders: true,
            cache_size_mb: 2048,
            async_loading: true,
        }'''
assert old in content, "pattern not found"
content = content.replace(old, new)

with open(path, 'w') as f:
    f.write(content)
print('Done')