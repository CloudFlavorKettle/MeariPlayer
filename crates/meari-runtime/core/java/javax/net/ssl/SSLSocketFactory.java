/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package javax.net.ssl;

import java.io.IOException;
import java.net.InetAddress;
import java.net.Socket;
import javax.net.SocketFactory;

/** 보안 연결용 소켓을 만들어 주는 곳. 메아리에는 보안 연결이 없다: 만들려고 하면 IOException이 난다. */
public abstract class SSLSocketFactory extends SocketFactory {
    private static SSLSocketFactory defaultFactory;

    public SSLSocketFactory() {
    }

    public static synchronized SocketFactory getDefault() {
        if (defaultFactory == null) {
            defaultFactory = new Unavailable();
        }
        return defaultFactory;
    }

    public abstract String[] getDefaultCipherSuites();

    public abstract String[] getSupportedCipherSuites();

    public abstract Socket createSocket(Socket s, String host, int port, boolean autoClose)
            throws IOException;

    /** 메아리의 것: 무엇을 만들라고 해도 없다고 한다. */
    static final class Unavailable extends SSLSocketFactory {
        private static IOException none() {
            dev.meari.android.Host.notice("SSLSocketFactory.createSocket (보안 연결 없음)");
            return new java.net.ConnectException("Network is unreachable (no TLS in this runtime)");
        }

        @Override
        public String[] getDefaultCipherSuites() {
            return new String[0];
        }

        @Override
        public String[] getSupportedCipherSuites() {
            return new String[0];
        }

        @Override
        public Socket createSocket() throws IOException {
            throw none();
        }

        @Override
        public Socket createSocket(Socket s, String host, int port, boolean autoClose)
                throws IOException {
            throw none();
        }

        @Override
        public Socket createSocket(String host, int port) throws IOException {
            throw none();
        }

        @Override
        public Socket createSocket(String host, int port, InetAddress localHost, int localPort)
                throws IOException {
            throw none();
        }

        @Override
        public Socket createSocket(InetAddress host, int port) throws IOException {
            throw none();
        }

        @Override
        public Socket createSocket(InetAddress address, int port, InetAddress localAddress,
                int localPort) throws IOException {
            throw none();
        }
    }
}
