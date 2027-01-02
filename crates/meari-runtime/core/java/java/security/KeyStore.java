/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.security;

import java.io.IOException;
import java.io.InputStream;
import java.util.Collections;
import java.util.Enumeration;

/** 열쇠와 인증서를 넣어 두는 곳. 메아리의 것은 언제나 비어 있다. */
public class KeyStore {
    private final String type;

    private KeyStore(String type) {
        this.type = type;
    }

    public static KeyStore getInstance(String type) throws KeyStoreException {
        if (type == null) {
            throw new NullPointerException("type == null");
        }
        return new KeyStore(type);
    }

    public static KeyStore getInstance(String type, String provider) throws KeyStoreException {
        return getInstance(type);
    }

    public static final String getDefaultType() {
        return "BKS";
    }

    public final String getType() {
        return type;
    }

    public final void load(InputStream stream, char[] password)
            throws IOException, NoSuchAlgorithmException, java.security.cert.CertificateException {
        if (stream != null) {
            dev.meari.android.Host.notice("KeyStore.load (열쇠 묶음 읽기 없음: 빈 것으로 둔다)");
        }
    }

    public final Enumeration<String> aliases() throws KeyStoreException {
        return Collections.enumeration(new java.util.ArrayList<String>());
    }

    public final boolean containsAlias(String alias) throws KeyStoreException {
        return false;
    }

    public final int size() throws KeyStoreException {
        return 0;
    }

    public final java.security.cert.Certificate getCertificate(String alias)
            throws KeyStoreException {
        return null;
    }

    public final void setCertificateEntry(String alias, java.security.cert.Certificate cert)
            throws KeyStoreException {
        throw new KeyStoreException("KeyStore is read-only in this runtime");
    }

    public final void deleteEntry(String alias) throws KeyStoreException {
    }
}
