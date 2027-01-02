/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package javax.net;

import java.io.IOException;
import java.net.InetAddress;
import java.net.Socket;
import java.net.UnknownHostException;

/** 소켓을 만들어 주는 곳. 기본 것은 보통 소켓을 만든다 (메아리에서는 이어지지 않는다). */
public abstract class SocketFactory {
    private static SocketFactory defaultFactory;

    protected SocketFactory() {
    }

    public static synchronized SocketFactory getDefault() {
        if (defaultFactory == null) {
            defaultFactory = new SocketFactory() {
                @Override
                public Socket createSocket() throws IOException {
                    return new Socket();
                }

                @Override
                public Socket createSocket(String host, int port) throws IOException {
                    return new Socket(host, port);
                }

                @Override
                public Socket createSocket(String host, int port, InetAddress localHost,
                        int localPort) throws IOException {
                    return new Socket(host, port, localHost, localPort);
                }

                @Override
                public Socket createSocket(InetAddress host, int port) throws IOException {
                    return new Socket(host, port);
                }

                @Override
                public Socket createSocket(InetAddress address, int port,
                        InetAddress localAddress, int localPort) throws IOException {
                    return new Socket(address, port, localAddress, localPort);
                }
            };
        }
        return defaultFactory;
    }

    public Socket createSocket() throws IOException {
        throw new java.net.SocketException("Unconnected sockets not implemented");
    }

    public abstract Socket createSocket(String host, int port)
            throws IOException, UnknownHostException;

    public abstract Socket createSocket(String host, int port, InetAddress localHost,
            int localPort) throws IOException, UnknownHostException;

    public abstract Socket createSocket(InetAddress host, int port) throws IOException;

    public abstract Socket createSocket(InetAddress address, int port, InetAddress localAddress,
            int localPort) throws IOException;
}
