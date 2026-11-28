path = r'D:\XSTL\crates\xstl\src\ui\game_selector.rs'
with open(path, 'r') as f:
    content = f.read()
content = content.replace(
    'let publisher = extract_attr(&content, "PublisherDisplayName")',
    'let _publisher = extract_attr(&content, "PublisherDisplayName")'
)
with open(path, 'w') as f:
    f.write(content)
print('Done')