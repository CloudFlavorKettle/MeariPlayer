/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.net;

import java.io.Closeable;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;

/**
 * 다른 컴퓨터와 잇는 줄. 메아리는 인터넷에 나가지 않는다: 만들 수는 있지만 이으려고 하면 그
 * 컴퓨터에 닿지 못했을 때처럼 ConnectException이 난다 (앱이 받을 수 있는 자바 예외다).
 */
public class Socket implements Closeable {
    private boolean closed;
    private int timeout;
    private boolean keepAlive;
    private boolean noDelay;
    private boolean reuse;

    public Socket() {
    }

    public Socket(Proxy proxy) {
    }

    public Socket(String host, int port) throws IOException {
        connect(new InetSocketAddress(InetAddress.getByName(host), port));
    }

    public Socket(InetAddress address, int port) throws IOException {
        connect(new InetSocketAddress(address, port));
    }

    public Socket(String host, int port, InetAddress localAddr, int localPort) throws IOException {
        this(host, port);
    }

    public Socket(InetAddress address, int port, InetAddress localAddr, int localPort)
            throws IOException {
        this(address, port);
    }

    public void connect(SocketAddress endpoint) throws IOException {
        connect(endpoint, 0);
    }

    public void connect(SocketAddress endpoint, int timeout) throws IOException {
        if (closed) {
            throw new SocketException("Socket is closed");
        }
        dev.meari.android.Host.notice("java.net.Socket.connect (인터넷에 나가지 않음)");
        throw new ConnectException("failed to connect to " + endpoint
                + ": Network is unreachable");
    }

    public void bind(SocketAddress bindpoint) throws IOException {
    }

    public InputStream getInputStream() throws IOException {
        throw new SocketException("Socket is not connected");
    }

    public OutputStream getOutputStream() throws IOException {
        throw new SocketException("Socket is not connected");
    }

    public InetAddress getInetAddress() {
        return null;
    }

    public InetAddress getLocalAddress() {
        return Inet4Address.ANY;
    }

    public int getPort() {
        return 0;
    }

    public int getLocalPort() {
        return -1;
    }

    public SocketAddress getRemoteSocketAddress() {
        return null;
    }

    public SocketAddress getLocalSocketAddress() {
        return null;
    }

    public boolean isConnected() {
        return false;
    }

    public boolean isBound() {
        return false;
    }

    public boolean isClosed() {
        return closed;
    }

    public boolean isInputShutdown() {
        return false;
    }

    public boolean isOutputShutdown() {
        return false;
    }

    public void shutdownInput() throws IOException {
    }

    public void shutdownOutput() throws IOException {
    }

    public synchronized void setSoTimeout(int timeout) throws SocketException {
        this.timeout = timeout;
    }

    public synchronized int getSoTimeout() throws SocketException {
        return timeout;
    }

    public void setTcpNoDelay(boolean on) throws SocketException {
        noDelay = on;
    }

    public boolean getTcpNoDelay() throws SocketException {
        return noDelay;
    }

    public void setKeepAlive(boolean keepAlive) throws SocketException {
        this.keepAlive = keepAlive;
    }

    public boolean getKeepAlive() throws SocketException {
        return keepAlive;
    }

    public void setReuseAddress(boolean reuse) throws SocketException {
        this.reuse = reuse;
    }

    public boolean getReuseAddress() throws SocketException {
        return reuse;
    }

    public void setSoLinger(boolean on, int timeout) throws SocketException {
    }

    public int getSoLinger() throws SocketException {
        return -1;
    }

    public void setSendBufferSize(int size) throws SocketException {
    }

    public int getSendBufferSize() throws SocketException {
        return 65536;
    }

    public void setReceiveBufferSize(int size) throws SocketException {
    }

    public int getReceiveBufferSize() throws SocketException {
        return 65536;
    }

    public void setTrafficClass(int value) throws SocketException {
    }

    public void setPerformancePreferences(int connectionTime, int latency, int bandwidth) {
    }

    @Override
    public synchronized void close() throws IOException {
        closed = true;
    }

    @Override
    public String toString() {
        return "Socket[unconnected]";
    }
}
