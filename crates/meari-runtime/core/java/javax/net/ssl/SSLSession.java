/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package javax.net.ssl;

import java.security.Principal;
import java.security.cert.Certificate;

/** 보안 연결 하나에 대한 것. 메아리에서는 만들어지지 않는다 (틀만 있다). */
public interface SSLSession {
    String getCipherSuite();

    String getProtocol();

    String getPeerHost();

    int getPeerPort();

    byte[] getId();

    long getCreationTime();

    long getLastAccessedTime();

    Certificate[] getPeerCertificates() throws SSLPeerUnverifiedException;

    Certificate[] getLocalCertificates();

    Principal getPeerPrincipal() throws SSLPeerUnverifiedException;

    Principal getLocalPrincipal();

    boolean isValid();

    void invalidate();

    int getApplicationBufferSize();

    int getPacketBufferSize();

    Object getValue(String name);

    String[] getValueNames();

    void putValue(String name, Object value);

    void removeValue(String name);
}
