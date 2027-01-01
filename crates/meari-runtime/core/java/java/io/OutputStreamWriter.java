/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 *
 * AOSP의 OutputStreamWriter는 글자 변환을 ICU(기계어 라이브러리)에 맡기므로 가져오지
 * 않고, 공개된 API 설명에 맞춰 새로 썼다. UTF-8, US-ASCII, ISO-8859-1을 지원한다.
 */
package java.io;

/**
 * 글자 스트림을 바이트 스트림으로 바꾼다. 인코딩을 주지 않으면 UTF-8이다.
 * 그 인코딩에 없는 글자는 '?'로 쓴다.
 */
public class OutputStreamWriter extends Writer {
    private static final int UTF_8 = 0, ASCII = 1;

    private final OutputStream out;
    private final int charset;
    private boolean closed;
    /** 보충 문자의 앞쪽 절반만 받았을 때 그것. 없으면 -1. */
    private int pendingHigh = -1;
    private byte[] bytes = new byte[256];

    public OutputStreamWriter(OutputStream out) {
        super(out);
        this.out = out;
        this.charset = UTF_8;
    }

    public OutputStreamWriter(OutputStream out, final String charsetName)
            throws UnsupportedEncodingException {
        super(out);
        if (charsetName == null) {
            throw new NullPointerException("charsetName == null");
        }
        this.out = out;
        this.charset = InputStreamReader.charsetId(charsetName);
    }

    /** Charset 객체로 인코딩을 고른다. 지원하지 않는 인코딩이면 IllegalArgumentException. */
    public OutputStreamWriter(OutputStream out, java.nio.charset.Charset charset) {
        super(out);
        this.out = out;
        try {
            this.charset = InputStreamReader.charsetId(charset.name());
        } catch (UnsupportedEncodingException e) {
            throw new IllegalArgumentException("지원하지 않는 인코딩: " + charset.name());
        }
    }

    @Override
    public void close() throws IOException {
        synchronized (lock) {
            if (!closed) {
                flush();
                closed = true;
                out.close();
            }
        }
    }

    @Override
    public void flush() throws IOException {
        synchronized (lock) {
            checkOpen();
            out.flush();
        }
    }

    /** 이 라이터의 인코딩 이름. 닫혔으면 null. */
    public String getEncoding() {
        return closed ? null : InputStreamReader.charsetName(charset);
    }

    @Override
    public void write(char[] buffer, int offset, int count) throws IOException {
        synchronized (lock) {
            checkOpen();
            if ((offset | count) < 0 || offset > buffer.length || buffer.length - offset < count) {
                throw new ArrayIndexOutOfBoundsException(
                        "length=" + buffer.length + "; regionStart=" + offset
                        + "; regionLength=" + count);
            }
            // 글자 하나는 많아야 3바이트, 서러게이트 쌍은 4바이트다.
            int needed = count * 3 + 4;
            if (bytes.length < needed) {
                bytes = new byte[needed];
            }
            int n = 0;
            for (int i = offset; i < offset + count; i++) {
                n = encode(buffer[i], n);
            }
            out.write(bytes, 0, n);
        }
    }

    @Override
    public void write(int oneChar) throws IOException {
        synchronized (lock) {
            checkOpen();
            int n = encode((char) oneChar, 0);
            out.write(bytes, 0, n);
        }
    }

    @Override
    public void write(String str, int offset, int count) throws IOException {
        if (str == null) {
            throw new NullPointerException("str == null");
        }
        if ((offset | count) < 0 || offset > str.length() || str.length() - offset < count) {
            throw new StringIndexOutOfBoundsException(
                    "length=" + str.length() + "; regionStart=" + offset
                    + "; regionLength=" + count);
        }
        char[] chars = new char[count];
        str.getChars(offset, offset + count, chars, 0);
        write(chars, 0, count);
    }

    private void checkOpen() throws IOException {
        if (closed) {
            throw new IOException("Writer is closed");
        }
    }

    /** 글자 하나를 bytes의 n번째부터 적고 새 n을 돌려준다. */
    private int encode(char c, int n) {
        if (charset != UTF_8) {
            int limit = charset == ASCII ? 0x7f : 0xff;
            bytes[n++] = (byte) (c <= limit ? c : '?');
            return n;
        }
        if (pendingHigh != -1) {
            int high = pendingHigh;
            pendingHigh = -1;
            if (c >= 0xdc00 && c <= 0xdfff) {
                int code = 0x10000 + ((high - 0xd800) << 10) + (c - 0xdc00);
                bytes[n++] = (byte) (0xf0 | (code >> 18));
                bytes[n++] = (byte) (0x80 | ((code >> 12) & 0x3f));
                bytes[n++] = (byte) (0x80 | ((code >> 6) & 0x3f));
                bytes[n++] = (byte) (0x80 | (code & 0x3f));
                return n;
            }
            bytes[n++] = '?';   // 짝 없는 앞쪽 절반
        }
        if (c < 0x80) {
            bytes[n++] = (byte) c;
        } else if (c < 0x800) {
            bytes[n++] = (byte) (0xc0 | (c >> 6));
            bytes[n++] = (byte) (0x80 | (c & 0x3f));
        } else if (c >= 0xd800 && c <= 0xdbff) {
            pendingHigh = c;
        } else if (c >= 0xdc00 && c <= 0xdfff) {
            bytes[n++] = '?';   // 짝 없는 뒤쪽 절반
        } else {
            bytes[n++] = (byte) (0xe0 | (c >> 12));
            bytes[n++] = (byte) (0x80 | ((c >> 6) & 0x3f));
            bytes[n++] = (byte) (0x80 | (c & 0x3f));
        }
        return n;
    }
}
