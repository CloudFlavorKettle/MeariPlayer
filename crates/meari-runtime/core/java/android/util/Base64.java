/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

/** 바이트들을 글자 64가지로 적기(Base64)와 되돌리기. */
public class Base64 {
    public static final int DEFAULT = 0;
    public static final int NO_PADDING = 1;
    public static final int NO_WRAP = 2;
    public static final int CRLF = 4;
    public static final int URL_SAFE = 8;
    public static final int NO_CLOSE = 16;

    private static final String STANDARD =
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    private static final String WEB =
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

    private Base64() {
    }

    public static byte[] decode(String str, int flags) {
        return decode(bytes(str), flags);
    }

    public static byte[] decode(byte[] input, int flags) {
        return decode(input, 0, input.length, flags);
    }

    /** 표준 글자와 웹용 글자를 모두 받고, 빈칸과 줄 바꿈은 건너뛴다. */
    public static byte[] decode(byte[] input, int offset, int len, int flags) {
        byte[] out = new byte[len * 3 / 4 + 3];
        int count = 0;
        int bits = 0;
        int have = 0;
        boolean ended = false;
        for (int i = offset; i < offset + len; i++) {
            int c = input[i] & 0xFF;
            int value;
            if (c >= 'A' && c <= 'Z') {
                value = c - 'A';
            } else if (c >= 'a' && c <= 'z') {
                value = c - 'a' + 26;
            } else if (c >= '0' && c <= '9') {
                value = c - '0' + 52;
            } else if (c == '+' || c == '-') {
                value = 62;
            } else if (c == '/' || c == '_') {
                value = 63;
            } else if (c == '=') {
                ended = true;
                continue;
            } else if (c == ' ' || c == '\n' || c == '\r' || c == '\t') {
                continue;
            } else {
                throw new IllegalArgumentException("bad base-64");
            }
            if (ended) {
                throw new IllegalArgumentException("bad base-64");
            }
            bits = (bits << 6) | value;
            have += 6;
            if (have >= 8) {
                have -= 8;
                out[count++] = (byte) (bits >> have);
            }
        }
        if (have >= 6) {
            throw new IllegalArgumentException("bad base-64");
        }
        byte[] result = new byte[count];
        System.arraycopy(out, 0, result, 0, count);
        return result;
    }

    public static String encodeToString(byte[] input, int flags) {
        return text(encode(input, flags));
    }

    public static String encodeToString(byte[] input, int offset, int len, int flags) {
        return text(encode(input, offset, len, flags));
    }

    public static byte[] encode(byte[] input, int flags) {
        return encode(input, 0, input.length, flags);
    }

    public static byte[] encode(byte[] input, int offset, int len, int flags) {
        String alphabet = (flags & URL_SAFE) != 0 ? WEB : STANDARD;
        boolean pad = (flags & NO_PADDING) == 0;
        boolean wrap = (flags & NO_WRAP) == 0;
        String newline = (flags & CRLF) != 0 ? "\r\n" : "\n";
        StringBuilder out = new StringBuilder(len * 4 / 3 + 8);
        int line = 0;
        for (int i = 0; i < len; i += 3) {
            int left = len - i;
            int b0 = input[offset + i] & 0xFF;
            int b1 = left > 1 ? input[offset + i + 1] & 0xFF : 0;
            int b2 = left > 2 ? input[offset + i + 2] & 0xFF : 0;
            out.append(alphabet.charAt(b0 >> 2));
            out.append(alphabet.charAt(((b0 & 3) << 4) | (b1 >> 4)));
            if (left > 1) {
                out.append(alphabet.charAt(((b1 & 15) << 2) | (b2 >> 6)));
            } else if (pad) {
                out.append('=');
            }
            if (left > 2) {
                out.append(alphabet.charAt(b2 & 63));
            } else if (pad) {
                out.append('=');
            }
            line += 4;
            // 폰에서처럼 76글자마다 줄을 바꾼다.
            if (wrap && line == 76 && i + 3 < len) {
                out.append(newline);
                line = 0;
            }
        }
        if (wrap && len > 0) {
            out.append(newline);
        }
        return bytes(out.toString());
    }

    private static byte[] bytes(String text) {
        byte[] out = new byte[text.length()];
        for (int i = 0; i < out.length; i++) {
            out[i] = (byte) text.charAt(i);
        }
        return out;
    }

    private static String text(byte[] bytes) {
        char[] out = new char[bytes.length];
        for (int i = 0; i < out.length; i++) {
            out[i] = (char) (bytes[i] & 0xFF);
        }
        return new String(out);
    }
}
