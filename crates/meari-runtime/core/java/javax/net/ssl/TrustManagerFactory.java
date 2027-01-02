/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package javax.net.ssl;

import java.security.KeyStore;
import java.security.KeyStoreException;
import java.security.NoSuchAlgorithmException;
import java.security.cert.CertificateException;
import java.security.cert.X509Certificate;

/**
 * 믿을 인증서를 따지는 것을 만들어 주는 곳. 메아리에는 믿는 인증서 목록이 없다: 아무 인증서도
 * 믿지 않는 것 하나를 준다 (보안 연결 자체가 없어서 실제로 불릴 일은 없다).
 */
public class TrustManagerFactory {
    private final String algorithm;

    private TrustManagerFactory(String algorithm) {
        this.algorithm = algorithm;
    }

    public static final String getDefaultAlgorithm() {
        return "PKIX";
    }

    public static final TrustManagerFactory getInstance(String algorithm)
            throws NoSuchAlgorithmException {
        if (algorithm == null) {
            throw new NullPointerException("algorithm == null");
        }
        return new TrustManagerFactory(algorithm);
    }

    public static final TrustManagerFactory getInstance(String algorithm, String provider)
            throws NoSuchAlgorithmException {
        return getInstance(algorithm);
    }

    public final String getAlgorithm() {
        return algorithm;
    }

    public final void init(KeyStore ks) throws KeyStoreException {
    }

    public final TrustManager[] getTrustManagers() {
        return new TrustManager[] {new X509TrustManager() {
            @Override
            public void checkClientTrusted(X509Certificate[] chain, String authType)
                    throws CertificateException {
                throw new CertificateException("No trusted certificates in this runtime");
            }

            @Override
            public void checkServerTrusted(X509Certificate[] chain, String authType)
                    throws CertificateException {
                throw new CertificateException("No trusted certificates in this runtime");
            }

            @Override
            public X509Certificate[] getAcceptedIssuers() {
                return new X509Certificate[0];
            }
        }};
    }
}
