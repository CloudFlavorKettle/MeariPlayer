/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 *
 * AOSP의 InputStreamReader는 글자 변환을 ICU(기계어 라이브러리)에 맡기므로 가져오지
 * 않고, 공개된 API 설명에 맞춰 새로 썼다. UTF-8, US-ASCII, ISO-8859-1을 지원한다.
 */
package java.io;

/**
 * 바이트 스트림을 글자 스트림으로 바꾼다. 인코딩을 주지 않으면 UTF-8이다.
 */
public class InputStreamReader extends Reader {
    private static final int UTF_8 = 0, ASCII = 1, LATIN_1 = 2;

    private InputStream in;
    private final int charset;
    private final String charsetName;
    private final byte[] bytes = new byte[8192];
    private int pos, limit;
    private boolean endOfInput;
    /** 보충 문자(U+10000 이상)의 뒤쪽 절반. 다음 읽기에서 내준다. 없으면 -1. */
    private int pendingLow = -1;

    public InputStreamReader(InputStream in) {
        super(in);
        this.in = in;
        this.charset = UTF_8;
        this.charsetName = "UTF-8";
    }

    public InputStreamReader(InputStream in, final String charsetName)
            throws UnsupportedEncodingException {
        super(in);
        if (charsetName == null) {
            throw new NullPointerException("charsetName == null");
        }
        this.in = in;
        this.charset = charsetId(charsetName);
        this.charsetName = CHARSET_NAMES[this.charset];
    }

    /** Charset 객체로 인코딩을 고른다. 지원하지 않는 인코딩이면 IllegalArgumentException. */
    public InputStreamReader(InputStream in, java.nio.charset.Charset charset) {
        super(in);
        this.in = in;
        try {
            this.charset = InputStreamReader.charsetId(charset.name());
        } catch (UnsupportedEncodingException e) {
            throw new IllegalArgumentException("지원하지 않는 인코딩: " + charset.name());
        }
        this.charsetName = CHARSET_NAMES[this.charset];
    }

    private static final String[] CHARSET_NAMES = {"UTF-8", "US-ASCII", "ISO-8859-1"};

    /** 인코딩 이름을 번호로 바꾼다. OutputStreamWriter도 쓴다. */
    static int charsetId(String name) throws UnsupportedEncodingException {
        String upper = name.toUpperCase().replace('_', '-');
        if (upper.equals("UTF-8") || upper.equals("UTF8")) return UTF_8;
        if (upper.equals("US-ASCII") || upper.equals("ASCII")) return ASCII;
        if (upper.equals("ISO-8859-1") || upper.equals("ISO8859-1") || upper.equals("LATIN1")) {
            return LATIN_1;
        }
        throw new UnsupportedEncodingException(name);
    }

    static String charsetName(int id) {
        return CHARSET_NAMES[id];
    }

    @Override
    public void close() throws IOException {
        synchronized (lock) {
            if (in != null) {
                in.close();
                in = null;
            }
        }
    }

    /** 이 리더의 인코딩 이름. 닫혔으면 null. */
    public String getEncoding() {
        return in == null ? null : charsetName;
    }

    @Override
    public int read() throws IOException {
        synchronized (lock) {
            checkOpen();
            return next();
        }
    }

    @Override
    public int read(char[] buffer, int offset, int count) throws IOException {
        synchronized (lock) {
            checkOpen();
            if ((offset | count) < 0 || offset > buffer.length || buffer.length - offset < count) {
                throw new ArrayIndexOutOfBoundsException(
                        "length=" + buffer.length + "; regionStart=" + offset
                        + "; regionLength=" + count);
            }
            if (count == 0) {
                return 0;
            }
            // 첫 글자는 올 때까지 기다리고, 그 뒤로는 이미 받아 둔 바이트만 쓴다.
            int c = next();
            if (c == -1) {
                return -1;
            }
            buffer[offset] = (char) c;
            int done = 1;
            while (done < count && (pendingLow != -1 || pos < limit)) {
                c = next();
                if (c == -1) {
                    break;
                }
                buffer[offset + done++] = (char) c;
            }
            return done;
        }
    }

    @Override
    public boolean ready() throws IOException {
        synchronized (lock) {
            checkOpen();
            return pendingLow != -1 || pos < limit || in.available() > 0;
        }
    }

    private void checkOpen() throws IOException {
        if (in == null) {
            throw new IOException("InputStreamReader is closed");
        }
    }

    /** 다음 바이트(0~255). 끝이면 -1. */
    private int nextByte() throws IOException {
        if (pos == limit) {
            if (endOfInput) {
                return -1;
            }
            int read = in.read(bytes, 0, bytes.length);
            if (read <= 0) {
                endOfInput = read < 0;
                pos = limit = 0;
                return -1;
            }
            pos = 0;
            limit = read;
        }
        return bytes[pos++] & 0xff;
    }

    /** 다음 글자(UTF-16 단위). 끝이면 -1. */
    private int next() throws IOException {
        if (pendingLow != -1) {
            int low = pendingLow;
            pendingLow = -1;
            return low;
        }
        int first = nextByte();
        if (first == -1) {
            return -1;
        }
        if (charset == LATIN_1) {
            return first;
        }
        if (first < 0x80) {
            return first;
        }
        if (charset == ASCII) {
            return 0xfffd;
        }

        // UTF-8. 잘못된 바이트는 U+FFFD가 되고, 그 뒤의 바이트는 새로 해석한다.
        int more;
        int code;
        int min = 0x80, max = 0xbf;   // 둘째 바이트가 있어야 할 범위
        if (first >= 0xc2 && first <= 0xdf) {
            more = 1;
            code = first & 0x1f;
        } else if (first >= 0xe0 && first <= 0xef) {
            more = 2;
            code = first & 0x0f;
            if (first == 0xe0) min = 0xa0;
            if (first == 0xed) max = 0x9f;
        } else if (first >= 0xf0 && first <= 0xf4) {
            more = 3;
            code = first & 0x07;
            if (first == 0xf0) min = 0x90;
            if (first == 0xf4) max = 0x8f;
        } else {
            return 0xfffd;
        }
        for (int i = 0; i < more; i++) {
            int b = nextByte();
            if (b == -1) {
                return 0xfffd;
            }
            if (b < min || b > max) {
                pos--;   // 이 바이트는 다음 글자의 시작일 수 있다
                return 0xfffd;
            }
            code = (code << 6) | (b & 0x3f);
            min = 0x80;
            max = 0xbf;
        }
        if (code >= 0x10000) {
            code -= 0x10000;
            pendingLow = 0xdc00 | (code & 0x3ff);
            return 0xd800 | (code >> 10);
        }
        return code;
    }
}
