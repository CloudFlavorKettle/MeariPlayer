/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package javax.security.auth.x500;

import java.io.Serializable;
import java.security.Principal;

/** 인증서에 적힌 이름 ("CN=…, O=…" 꼴). 글자 그대로 담는다. */
public final class X500Principal implements Serializable, Principal {
    private static final long serialVersionUID = -500463348111345721L;
    public static final String CANONICAL = "CANONICAL";
    public static final String RFC1779 = "RFC1779";
    public static final String RFC2253 = "RFC2253";

    private final String name;

    public X500Principal(String name) {
        if (name == null) {
            throw new NullPointerException("name == null");
        }
        this.name = name;
    }

    @Override
    public String getName() {
        return name;
    }

    public String getName(String format) {
        return name;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof X500Principal && name.equals(((X500Principal) other).name);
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
