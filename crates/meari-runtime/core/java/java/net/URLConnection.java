/*
 * 메아리 플레이어의 자바 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.net;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;

/** 주소에 잇는 길. 메아리는 인터넷에 나가지 않아서, 이으려고 하면 connect가 예외를 던진다. */
public abstract class URLConnection {
    protected URL url;
    protected boolean connected;
    protected boolean doInput = true;
    protected boolean doOutput;
    protected boolean useCaches = true;
    protected boolean allowUserInteraction;
    protected long ifModifiedSince;
    private int connectTimeout;
    private int readTimeout;
    private final ArrayList<String> requestKeys = new ArrayList<String>();
    private final ArrayList<String> requestValues = new ArrayList<String>();

    protected URLConnection(URL url) {
        this.url = url;
    }

    public abstract void connect() throws IOException;

    public URL getURL() {
        return url;
    }

    public InputStream getInputStream() throws IOException {
        connect();
        throw new UnknownServiceException("Does not support input");
    }

    public OutputStream getOutputStream() throws IOException {
        connect();
        throw new UnknownServiceException("Does not support output");
    }

    public Object getContent() throws IOException {
        return getInputStream();
    }

    public String getContentType() {
        return null;
    }

    public String getContentEncoding() {
        return null;
    }

    public int getContentLength() {
        return -1;
    }

    public long getContentLengthLong() {
        return -1;
    }

    public long getDate() {
        return 0;
    }

    public long getExpiration() {
        return 0;
    }

    public long getLastModified() {
        return 0;
    }

    public String getHeaderField(String key) {
        return null;
    }

    public String getHeaderField(int pos) {
        return null;
    }

    public String getHeaderFieldKey(int pos) {
        return null;
    }

    public int getHeaderFieldInt(String field, int defaultValue) {
        return defaultValue;
    }

    public long getHeaderFieldDate(String field, long defaultValue) {
        return defaultValue;
    }

    public Map<String, List<String>> getHeaderFields() {
        return Collections.emptyMap();
    }

    public void setRequestProperty(String field, String newValue) {
        int at = requestKeys.indexOf(field);
        if (at >= 0) {
            requestValues.set(at, newValue);
        } else {
            addRequestProperty(field, newValue);
        }
    }

    public void addRequestProperty(String field, String newValue) {
        if (field == null) {
            throw new NullPointerException("field == null");
        }
        requestKeys.add(field);
        requestValues.add(newValue);
    }

    public String getRequestProperty(String field) {
        int at = requestKeys.lastIndexOf(field);
        return at < 0 ? null : requestValues.get(at);
    }

    public void setDoInput(boolean newValue) {
        doInput = newValue;
    }

    public boolean getDoInput() {
        return doInput;
    }

    public void setDoOutput(boolean newValue) {
        doOutput = newValue;
    }

    public boolean getDoOutput() {
        return doOutput;
    }

    public void setUseCaches(boolean newValue) {
        useCaches = newValue;
    }

    public boolean getUseCaches() {
        return useCaches;
    }

    public void setDefaultUseCaches(boolean newValue) {
    }

    public void setAllowUserInteraction(boolean newValue) {
        allowUserInteraction = newValue;
    }

    public void setIfModifiedSince(long newValue) {
        ifModifiedSince = newValue;
    }

    public void setConnectTimeout(int timeoutMillis) {
        if (timeoutMillis < 0) {
            throw new IllegalArgumentException("timeoutMillis < 0");
        }
        connectTimeout = timeoutMillis;
    }

    public int getConnectTimeout() {
        return connectTimeout;
    }

    public void setReadTimeout(int timeoutMillis) {
        if (timeoutMillis < 0) {
            throw new IllegalArgumentException("timeoutMillis < 0");
        }
        readTimeout = timeoutMillis;
    }

    public int getReadTimeout() {
        return readTimeout;
    }

    public String toString() {
        return getClass().getName() + ":" + url;
    }
}
