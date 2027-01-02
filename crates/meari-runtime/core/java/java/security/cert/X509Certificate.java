/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.security.cert;

import java.math.BigInteger;
import java.security.Principal;
import java.util.Date;
import javax.security.auth.x500.X500Principal;

/** X.509 인증서. 메아리에서는 만들어지지 않는다 (틀만 있다). */
public abstract class X509Certificate extends Certificate {
    private static final long serialVersionUID = -2491127588187038216L;

    protected X509Certificate() {
        super("X.509");
    }

    public abstract int getVersion();

    public abstract BigInteger getSerialNumber();

    public abstract Principal getIssuerDN();

    public abstract Principal getSubjectDN();

    public X500Principal getIssuerX500Principal() {
        return new X500Principal(getIssuerDN().getName());
    }

    public X500Principal getSubjectX500Principal() {
        return new X500Principal(getSubjectDN().getName());
    }

    public abstract Date getNotBefore();

    public abstract Date getNotAfter();

    public abstract String getSigAlgName();
}
