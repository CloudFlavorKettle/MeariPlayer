/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package javax.net.ssl;

import java.security.KeyManagementException;
import java.security.NoSuchAlgorithmException;
import java.security.SecureRandom;

/**
 * 보안 연결의 설정 묶음. 메아리에는 보안 연결이 없다: 객체는 만들어지고 설정은 받지만, 여기서 나온
 * 소켓 공장은 소켓을 만들지 못한다 (IOException).
 */
public class SSLContext {
    private static SSLContext defaultContext;
    private final String protocol;

    private SSLContext(String protocol) {
        this.protocol = protocol;
    }

    public static synchronized SSLContext getDefault() throws NoSuchAlgorithmException {
        if (defaultContext == null) {
            defaultContext = new SSLContext("Default");
        }
        return defaultContext;
    }

    public static synchronized void setDefault(SSLContext sslContext) {
        if (sslContext == null) {
            throw new NullPointerException("sslContext == null");
        }
        defaultContext = sslContext;
    }

    public static SSLContext getInstance(String protocol) throws NoSuchAlgorithmException {
        if (protocol == null) {
            throw new NullPointerException("protocol == null");
        }
        return new SSLContext(protocol);
    }

    public static SSLContext getInstance(String protocol, String provider)
            throws NoSuchAlgorithmException {
        return getInstance(protocol);
    }

    public final String getProtocol() {
        return protocol;
    }

    public final void init(KeyManager[] km, TrustManager[] tm, SecureRandom sr)
            throws KeyManagementException {
    }

    public final SSLSocketFactory getSocketFactory() {
        return new SSLSocketFactory.Unavailable();
    }
}
