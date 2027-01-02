/*
 * 메아리 플레이어의 자바 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.net;

import java.io.IOException;
import java.io.InputStream;

/** 웹 주소에 잇는 길. 메아리는 인터넷에 나가지 않아서 잇는 데서 언제나 실패한다. */
public abstract class HttpURLConnection extends URLConnection {
    public static final int HTTP_OK = 200;
    public static final int HTTP_CREATED = 201;
    public static final int HTTP_ACCEPTED = 202;
    public static final int HTTP_NO_CONTENT = 204;
    public static final int HTTP_PARTIAL = 206;
    public static final int HTTP_MULT_CHOICE = 300;
    public static final int HTTP_MOVED_PERM = 301;
    public static final int HTTP_MOVED_TEMP = 302;
    public static final int HTTP_SEE_OTHER = 303;
    public static final int HTTP_NOT_MODIFIED = 304;
    public static final int HTTP_BAD_REQUEST = 400;
    public static final int HTTP_UNAUTHORIZED = 401;
    public static final int HTTP_FORBIDDEN = 403;
    public static final int HTTP_NOT_FOUND = 404;
    public static final int HTTP_BAD_METHOD = 405;
    public static final int HTTP_CLIENT_TIMEOUT = 408;
    public static final int HTTP_INTERNAL_ERROR = 500;
    public static final int HTTP_NOT_IMPLEMENTED = 501;
    public static final int HTTP_BAD_GATEWAY = 502;
    public static final int HTTP_UNAVAILABLE = 503;
    public static final int HTTP_GATEWAY_TIMEOUT = 504;

    protected String method = "GET";
    protected int responseCode = -1;
    protected String responseMessage;
    protected boolean instanceFollowRedirects = true;
    protected int chunkLength = -1;
    protected int fixedContentLength = -1;

    protected HttpURLConnection(URL url) {
        super(url);
    }

    public abstract void disconnect();

    public abstract boolean usingProxy();

    public InputStream getErrorStream() {
        return null;
    }

    public void setRequestMethod(String method) throws ProtocolException {
        String[] known = {"GET", "POST", "HEAD", "OPTIONS", "PUT", "DELETE", "TRACE", "PATCH"};
        for (int i = 0; i < known.length; i++) {
            if (known[i].equals(method)) {
                this.method = method;
                return;
            }
        }
        throw new ProtocolException("Unknown method '" + method + "'");
    }

    public String getRequestMethod() {
        return method;
    }

    public int getResponseCode() throws IOException {
        getInputStream();
        return responseCode;
    }

    public String getResponseMessage() throws IOException {
        getInputStream();
        return responseMessage;
    }

    public void setInstanceFollowRedirects(boolean followRedirects) {
        instanceFollowRedirects = followRedirects;
    }

    public boolean getInstanceFollowRedirects() {
        return instanceFollowRedirects;
    }

    public static void setFollowRedirects(boolean auto) {
    }

    public static boolean getFollowRedirects() {
        return true;
    }

    public void setFixedLengthStreamingMode(int contentLength) {
        fixedContentLength = contentLength;
    }

    public void setChunkedStreamingMode(int chunkLength) {
        this.chunkLength = chunkLength;
    }
}
