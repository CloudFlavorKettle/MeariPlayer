/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.net;

import java.io.Closeable;
import java.io.IOException;

/** 다른 컴퓨터가 이어 오기를 기다리는 곳. 메아리에는 없다: 열려고 하면 BindException이 난다. */
public class ServerSocket implements Closeable {
    private boolean closed;

    public ServerSocket() throws IOException {
    }

    public ServerSocket(int port) throws IOException {
        this(port, 50, null);
    }

    public ServerSocket(int port, int backlog) throws IOException {
        this(port, backlog, null);
    }

    public ServerSocket(int port, int backlog, InetAddress localAddress) throws IOException {
        bind(new InetSocketAddress(localAddress, port));
    }

    public void bind(SocketAddress localAddr) throws IOException {
        bind(localAddr, 50);
    }

    public void bind(SocketAddress localAddr, int backlog) throws IOException {
        dev.meari.android.Host.notice("java.net.ServerSocket.bind (인터넷에 나가지 않음)");
        throw new BindException("bind failed: Network is unreachable");
    }

    public Socket accept() throws IOException {
        throw new SocketException("Socket is not bound");
    }

    public InetAddress getInetAddress() {
        return null;
    }

    public int getLocalPort() {
        return -1;
    }

    public SocketAddress getLocalSocketAddress() {
        return null;
    }

    public boolean isBound() {
        return false;
    }

    public boolean isClosed() {
        return closed;
    }

    public void setSoTimeout(int timeout) throws SocketException {
    }

    public int getSoTimeout() throws IOException {
        return 0;
    }

    public void setReuseAddress(boolean reuse) throws SocketException {
    }

    @Override
    public void close() throws IOException {
        closed = true;
    }
}
