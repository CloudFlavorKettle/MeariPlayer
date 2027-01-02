/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.security.cert;

import java.io.InputStream;
import java.util.ArrayList;
import java.util.Collection;

/** 바이트들에서 인증서를 만드는 곳. 메아리에는 인증서를 읽는 부품이 없다: 만들라고 하면 예외다. */
public class CertificateFactory {
    private final String type;

    private CertificateFactory(String type) {
        this.type = type;
    }

    public static final CertificateFactory getInstance(String type) throws CertificateException {
        if (type == null) {
            throw new NullPointerException("type == null");
        }
        return new CertificateFactory(type);
    }

    public static final CertificateFactory getInstance(String type, String provider)
            throws CertificateException {
        return getInstance(type);
    }

    public final String getType() {
        return type;
    }

    public final Certificate generateCertificate(InputStream inStream)
            throws CertificateException {
        dev.meari.android.Host.notice("CertificateFactory.generateCertificate (인증서 읽기 없음)");
        throw new CertificateException("Certificate parsing is not available in this runtime");
    }

    public final Collection<? extends Certificate> generateCertificates(InputStream inStream)
            throws CertificateException {
        dev.meari.android.Host.notice("CertificateFactory.generateCertificates (인증서 읽기 없음)");
        return new ArrayList<Certificate>();
    }
}
