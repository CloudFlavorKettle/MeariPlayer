/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.net.http;

import java.security.cert.CertificateException;
import java.security.cert.X509Certificate;
import java.util.ArrayList;
import java.util.List;
import javax.net.ssl.X509TrustManager;

/** 인증서 따지는 것의 덧붙은 기능. 메아리에는 보안 연결이 없어, 넘겨받은 것에 그대로 묻는다. */
public class X509TrustManagerExtensions {
    private final X509TrustManager manager;

    public X509TrustManagerExtensions(X509TrustManager tm) throws IllegalArgumentException {
        if (tm == null) {
            throw new IllegalArgumentException("tm == null");
        }
        manager = tm;
    }

    public List<X509Certificate> checkServerTrusted(X509Certificate[] chain, String authType,
            String host) throws CertificateException {
        manager.checkServerTrusted(chain, authType);
        ArrayList<X509Certificate> out = new ArrayList<X509Certificate>();
        for (int i = 0; chain != null && i < chain.length; i++) {
            out.add(chain[i]);
        }
        return out;
    }

    public boolean isUserAddedCertificate(X509Certificate cert) {
        return false;
    }

    public boolean isSameTrustConfiguration(String hostname1, String hostname2) {
        return true;
    }
}
