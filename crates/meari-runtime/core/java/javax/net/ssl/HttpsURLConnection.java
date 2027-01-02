/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package javax.net.ssl;

import java.net.HttpURLConnection;
import java.net.URL;

/** 보안 연결로 여는 인터넷 주소. 메아리에서는 이어지지 않는다 (틀과 기본값만 있다). */
public abstract class HttpsURLConnection extends HttpURLConnection {
    private static HostnameVerifier defaultVerifier = new HostnameVerifier() {
        @Override
        public boolean verify(String hostname, SSLSession session) {
            return false;
        }
    };
    private static SSLSocketFactory defaultFactory;

    protected HostnameVerifier hostnameVerifier = defaultVerifier;
    private SSLSocketFactory factory;

    protected HttpsURLConnection(URL url) {
        super(url);
    }

    public static void setDefaultHostnameVerifier(HostnameVerifier v) {
        if (v == null) {
            throw new IllegalArgumentException("HostnameVerifier is null");
        }
        defaultVerifier = v;
    }

    public static HostnameVerifier getDefaultHostnameVerifier() {
        return defaultVerifier;
    }

    public static void setDefaultSSLSocketFactory(SSLSocketFactory sf) {
        if (sf == null) {
            throw new IllegalArgumentException("SSLSocketFactory is null");
        }
        defaultFactory = sf;
    }

    public static SSLSocketFactory getDefaultSSLSocketFactory() {
        if (defaultFactory == null) {
            defaultFactory = (SSLSocketFactory) SSLSocketFactory.getDefault();
        }
        return defaultFactory;
    }

    public void setHostnameVerifier(HostnameVerifier v) {
        hostnameVerifier = v;
    }

    public HostnameVerifier getHostnameVerifier() {
        return hostnameVerifier;
    }

    public void setSSLSocketFactory(SSLSocketFactory sf) {
        factory = sf;
    }

    public SSLSocketFactory getSSLSocketFactory() {
        return factory != null ? factory : getDefaultSSLSocketFactory();
    }

    public abstract String getCipherSuite();

    public abstract java.security.cert.Certificate[] getLocalCertificates();

    public abstract java.security.cert.Certificate[] getServerCertificates()
            throws SSLPeerUnverifiedException;
}
