/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package javax.net.ssl;

import java.security.cert.CertificateException;
import java.security.cert.X509Certificate;

public interface X509TrustManager extends TrustManager {
    void checkClientTrusted(X509Certificate[] chain, String authType) throws CertificateException;

    void checkServerTrusted(X509Certificate[] chain, String authType) throws CertificateException;

    X509Certificate[] getAcceptedIssuers();
}
