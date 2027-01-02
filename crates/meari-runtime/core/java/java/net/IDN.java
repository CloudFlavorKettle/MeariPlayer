/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.net;

/** 다른 나라 글자로 된 인터넷 이름 바꾸기. 메아리는 영문 이름만 그대로 돌려준다. */
public final class IDN {
    public static final int ALLOW_UNASSIGNED = 1;
    public static final int USE_STD3_ASCII_RULES = 2;

    private IDN() {
    }

    public static String toASCII(String input, int flags) {
        for (int i = 0; i < input.length(); i++) {
            if (input.charAt(i) > 0x7f) {
                throw new IllegalArgumentException("Invalid input to toASCII: " + input);
            }
        }
        return input;
    }

    public static String toASCII(String input) {
        return toASCII(input, 0);
    }

    public static String toUnicode(String input, int flags) {
        return input;
    }

    public static String toUnicode(String input) {
        return input;
    }
}
