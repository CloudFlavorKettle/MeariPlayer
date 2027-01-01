/*
 * 메아리 플레이어가 직접 쓴 파일. 공개된 API 설명에 맞춰 썼다.
 */
package java.util.regex;

/** 정규식의 문법이 틀렸다. */
public class PatternSyntaxException extends IllegalArgumentException {
    private static final long serialVersionUID = -3864639126226059009L;

    private String description;
    private String pattern;
    private int index = -1;

    public PatternSyntaxException(String description, String pattern, int index) {
        super(description + (pattern == null ? "" : ": " + pattern));
        this.description = description;
        this.pattern = pattern;
        this.index = index;
    }

    public String getDescription() {
        return description == null ? getMessage() : description;
    }

    public String getPattern() {
        return pattern;
    }

    /** 틀린 자리. 메아리는 자리를 알려 주지 못해 언제나 -1이다. */
    public int getIndex() {
        return index;
    }
}
