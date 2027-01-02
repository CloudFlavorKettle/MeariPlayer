/*
 * 메아리 플레이어가 직접 쓴 파일 (Apache-2.0). 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.nio.charset;

/**
 * 글자 인코딩의 이름표. 메아리가 아는 인코딩은 UTF-8, US-ASCII, ISO-8859-1, UTF-16 계열뿐이고,
 * 실제로 바꾸는 일은 런타임(문자열 쪽)이 이름을 보고 한다.
 */
public final class Charset implements Comparable<Charset> {
    private static final String[] KNOWN = {
        "UTF-8", "US-ASCII", "ISO-8859-1", "UTF-16", "UTF-16BE", "UTF-16LE",
    };

    private final String name;

    private Charset(String name) {
        this.name = name;
    }

    /** 이름의 모양(대소문자, "UTF8"·"ASCII"·"LATIN1" 같은 다른 이름)을 맞춘다. 모르면 null. */
    private static String canonical(String name) {
        String upper = name.toUpperCase(java.util.Locale.US);
        if (upper.equals("UTF8")) {
            return "UTF-8";
        }
        if (upper.equals("ASCII")) {
            return "US-ASCII";
        }
        if (upper.equals("LATIN1") || upper.equals("ISO8859_1") || upper.equals("ISO-8859-1")) {
            return "ISO-8859-1";
        }
        // 이름만 아는 것: 이 인코딩으로 글을 바꾸려 하면 그때 오류가 난다 (인터넷 부품이 이름표로만
        // 들고 있는 경우가 많다).
        if (upper.equals("UTF-32") || upper.equals("UTF-32BE") || upper.equals("UTF-32LE")) {
            return upper;
        }
        for (int i = 0; i < KNOWN.length; i++) {
            if (KNOWN[i].equals(upper)) {
                return KNOWN[i];
            }
        }
        return null;
    }

    public static Charset forName(String charsetName) {
        if (charsetName == null) {
            throw new IllegalArgumentException("charsetName == null");
        }
        String known = canonical(charsetName);
        if (known == null) {
            throw new UnsupportedCharsetException(charsetName);
        }
        return new Charset(known);
    }

    public static boolean isSupported(String charsetName) {
        return charsetName != null && canonical(charsetName) != null;
    }

    public static Charset defaultCharset() {
        return new Charset("UTF-8");
    }

    public String name() {
        return name;
    }

    public String displayName() {
        return name;
    }

    public boolean canEncode() {
        return true;
    }

    public int compareTo(Charset other) {
        return name.compareToIgnoreCase(other.name);
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Charset && name.equals(((Charset) other).name);
    }

    @Override
    public int hashCode() {
        return name.hashCode();
    }

    @Override
    public String toString() {
        return name;
    }
}
