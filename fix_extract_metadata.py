path = r'D:\XSTL\crates\xstl\src\config\game_profile.rs'
with open(path, 'r') as f:
    content = f.read()
content = content.replace(
    '        publisher,\n        developer: publisher.clone(),',
    '        publisher: publisher.clone(),\n        developer: publisher,'
)
with open(path, 'w') as f:
    f.write(content)
print('Done')