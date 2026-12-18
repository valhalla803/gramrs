/// Binary writer for Telegram's Type Language (TL) format.
pub struct TlWriter {
    buf: Vec<u8>,
}

impl TlWriter {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn write_u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_i64(&mut self, v: i64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_raw(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    /// Writes a TL `bytes` or `string` value with 4-byte alignment padding.
    pub fn write_bytes(&mut self, data: &[u8]) {
        let len = data.len();
        let header_len = if len < 254 {
            self.buf.push(len as u8);
            1
        } else {
            self.buf.push(0xfe);
            self.buf.push((len & 0xff) as u8);
            self.buf.push(((len >> 8) & 0xff) as u8);
            self.buf.push(((len >> 16) & 0xff) as u8);
            4
        };

        self.buf.extend_from_slice(data);

        let padding = (4 - ((header_len + len) % 4)) % 4;
        self.buf.resize(self.buf.len() + padding, 0);
    }

    /// Writes a TL `Vector<i64>` (constructor 0x1cb5c415).
    pub fn write_vec_i64(&mut self, values: &[i64]) {
        const VECTOR_ID: u32 = 0x1cb5_c415;
        self.write_u32(VECTOR_ID);
        self.write_i32(values.len() as i32);
        for &v in values {
            self.write_i64(v);
        }
    }
}

/// Binary reader for Telegram's Type Language (TL) format.
pub struct TlReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> TlReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// Returns the unread remainder of the buffer.
    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> &'a [u8] {
        &self.data[self.pos..]
    }

    pub fn read_exact(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.pos + n > self.data.len() {
            return Err(format!(
                "unexpected EOF: need {} bytes, {} remaining",
                n,
                self.data.len() - self.pos
            ));
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    pub fn read_u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.read_exact(4)?.try_into().unwrap()))
    }

    pub fn read_i32(&mut self) -> Result<i32, String> {
        Ok(i32::from_le_bytes(self.read_exact(4)?.try_into().unwrap()))
    }

    pub fn read_i64(&mut self) -> Result<i64, String> {
        Ok(i64::from_le_bytes(self.read_exact(8)?.try_into().unwrap()))
    }

    pub fn read_u128_bytes(&mut self) -> Result<[u8; 16], String> {
        Ok(self.read_exact(16)?.try_into().unwrap())
    }

    /// Reads a TL `bytes` or `string` value and skips 4-byte alignment padding.
    pub fn read_bytes(&mut self) -> Result<Vec<u8>, String> {
        let first = self.read_exact(1)?[0];
        let (len, header_len) = if first < 254 {
            (first as usize, 1usize)
        } else if first == 254 {
            let b = self.read_exact(3)?;
            let len = (b[0] as usize) | ((b[1] as usize) << 8) | ((b[2] as usize) << 16);
            (len, 4usize)
        } else {
            return Err(format!("invalid TL bytes length prefix: 0x{first:02x}"));
        };

        let payload = self.read_exact(len)?.to_vec();
        let padding = (4 - ((header_len + len) % 4)) % 4;
        if padding > 0 {
            self.read_exact(padding)?;
        }

        Ok(payload)
    }

    /// Reads a UTF-8 TL `string`.
    pub fn read_string(&mut self) -> Result<String, String> {
        let bytes = self.read_bytes()?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// Reads a TL `Vector<i64>` (constructor 0x1cb5c415).
    pub fn read_vec_i64(&mut self) -> Result<Vec<i64>, String> {
        const VECTOR_ID: u32 = 0x1cb5_c415;
        let id = self.read_u32()?;
        if id != VECTOR_ID {
            return Err(format!(
                "expected Vector constructor 0x{VECTOR_ID:08x}, got 0x{id:08x}"
            ));
        }
        let count = self.read_i32()?;
        if count < 0 {
            return Err(format!("negative vector length: {count}"));
        }
        let mut out = Vec::with_capacity(count as usize);
        for _ in 0..count {
            out.push(self.read_i64()?);
        }
        Ok(out)
    }
}
