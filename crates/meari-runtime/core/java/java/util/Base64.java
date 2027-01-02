/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util;

/**
 * 바이트들을 글자 64가지로 적기(Base64)와 되돌리기. 기본·웹용·줄 나눔(MIME) 세 가지.
 * 스트림을 감싸는 것(wrap)과 ByteBuffer를 받는 것은 없다.
 */
public class Base64 {
    private static final int NO_PADDING = 1;
    private static final int NO_WRAP = 2;
    private static final int CRLF = 4;
    private static final int URL_SAFE = 8;

    private Base64() {
    }

    public static Encoder getEncoder() {
        return new Encoder(NO_WRAP);
    }

    public static Encoder getUrlEncoder() {
        return new Encoder(NO_WRAP | URL_SAFE);
    }

    public static Encoder getMimeEncoder() {
        return new Encoder(CRLF);
    }

    public static Decoder getDecoder() {
        return new Decoder(false);
    }

    public static Decoder getUrlDecoder() {
        return new Decoder(false);
    }

    public static Decoder getMimeDecoder() {
        return new Decoder(true);
    }

    public static class Encoder {
        private final int flags;

        Encoder(int flags) {
            this.flags = flags;
        }

        public byte[] encode(byte[] src) {
            byte[] out = android.util.Base64.encode(src, flags);
            // 줄 나눔 방식도 자바에서는 맨 끝에 줄 바꿈을 붙이지 않는다.
            if ((flags & NO_WRAP) == 0 && out.length >= 2) {
                byte[] cut = new byte[out.length - 2];
                System.arraycopy(out, 0, cut, 0, cut.length);
                return cut;
            }
            return out;
        }

        public String encodeToString(byte[] src) {
            byte[] bytes = encode(src);
            char[] out = new char[bytes.length];
            for (int i = 0; i < out.length; i++) {
                out[i] = (char) (bytes[i] & 0xFF);
            }
            return new String(out);
        }

        public Encoder withoutPadding() {
            return new Encoder(flags | NO_PADDING);
        }
    }

    public static class Decoder {
        private final boolean lenient;

        Decoder(boolean lenient) {
            this.lenient = lenient;
        }

        public byte[] decode(byte[] src) {
            if (!lenient) {
                for (int i = 0; i < src.length; i++) {
                    if (src[i] == ' ' || src[i] == '\n' || src[i] == '\r' || src[i] == '\t') {
                        throw new IllegalArgumentException("Illegal base64 character");
                    }
                }
            }
            return android.util.Base64.decode(src, 0);
        }

        public byte[] decode(String src) {
            byte[] bytes = new byte[src.length()];
            for (int i = 0; i < bytes.length; i++) {
                bytes[i] = (byte) src.charAt(i);
            }
            return decode(bytes);
        }
    }
}
