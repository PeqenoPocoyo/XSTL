path = r'D:\XSTL\crates\xstl\src\hle\gameinput.rs'
with open(path, 'rb') as f:
    data = f.read()

old = b'const DEVICE_ID: [u8; 32] = *b"xstl gamepad 0'
idx = data.find(old)
if idx != -1:
    end = data.find(b'\n', idx)
    # "xcl gamepad 0" = 13 chars + 19 nulls = 32 bytes
    new_line = b'const DEVICE_ID: [u8; 32] = *b"xcl gamepad 0' + b'\x00' * 19 + b'";'
    data = data[:idx] + new_line + data[end:]
    with open(path, 'wb') as f:
        f.write(data)
    print('Fixed!')
else:
    print('Pattern not found')