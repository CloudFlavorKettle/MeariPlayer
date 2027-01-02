/*
 * 메아리 플레이어의 자바 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.net;

import java.io.IOException;
import java.io.InputStream;

/**
 * 인터넷 주소. 주소를 조각으로 나누는 일은 하지만, 메아리는 인터넷에 나가지 않는다: 열라고
 * 하면 그 컴퓨터를 찾지 못했을 때처럼 UnknownHostException이 난다.
 */
public final class URL implements java.io.Serializable {
    private final String protocol;
    private final String host;
    private final int port;
    private final String path;
    private final String query;
    private final String ref;

    public URL(String spec) throws MalformedURLException {
        this(null, spec);
    }

    public URL(URL context, String spec) throws MalformedURLException {
        if (spec == null) {
            throw new MalformedURLException();
        }
        spec = spec.trim();
        int colon = spec.indexOf(':');
        boolean hasProtocol = colon > 0;
        for (int i = 0; hasProtocol && i < colon; i++) {
            char c = spec.charAt(i);
            hasProtocol = Character.isLetterOrDigit(c) || c == '+' || c == '-' || c == '.';
        }
        if (!hasProtocol) {
            if (context == null) {
                throw new MalformedURLException("Protocol not found: " + spec);
            }
            // 상대 주소: 같은 곳의 다른 경로.
            String base = context.path;
            String joined;
            if (spec.startsWith("/")) {
                joined = spec;
            } else {
                int slash = base.lastIndexOf('/');
                joined = (slash >= 0 ? base.substring(0, slash + 1) : "/") + spec;
            }
            protocol = context.protocol;
            host = context.host;
            port = context.port;
            String[] parts = split(joined);
            path = parts[0];
            query = parts[1];
            ref = parts[2];
            return;
        }
        protocol = spec.substring(0, colon).toLowerCase();
        String rest = spec.substring(colon + 1);
        String where = "";
        if (rest.startsWith("//")) {
            int end = rest.length();
            for (int i = 2; i < rest.length(); i++) {
                char c = rest.charAt(i);
                if (c == '/' || c == '?' || c == '#') {
                    end = i;
                    break;
                }
            }
            where = rest.substring(2, end);
            rest = rest.substring(end);
        }
        int at = where.lastIndexOf('@');
        if (at >= 0) {
            where = where.substring(at + 1);
        }
        int portAt = where.lastIndexOf(':');
        int number = -1;
        if (portAt >= 0 && where.indexOf(']', portAt) < 0) {
            String digits = where.substring(portAt + 1);
            where = where.substring(0, portAt);
            if (digits.length() > 0) {
                try {
                    number = Integer.parseInt(digits);
                } catch (NumberFormatException e) {
                    throw new MalformedURLException("Invalid port: " + digits);
                }
            }
        }
        host = where;
        port = number;
        String[] parts = split(rest);
        path = parts[0];
        query = parts[1];
        ref = parts[2];
    }

    public URL(String protocol, String host, int port, String file)
            throws MalformedURLException {
        if (protocol == null) {
            throw new NullPointerException("protocol == null");
        }
        this.protocol = protocol;
        this.host = host == null ? "" : host;
        this.port = port;
        String[] parts = split(file == null ? "" : file);
        path = parts[0];
        query = parts[1];
        ref = parts[2];
    }

    public URL(String protocol, String host, int port, String file, URLStreamHandler handler)
            throws MalformedURLException {
        this(protocol, host, port, file);
    }

    public URL(String protocol, String host, String file) throws MalformedURLException {
        this(protocol, host, -1, file);
    }

    /** 경로, 물음, 조각으로 나눈다 (없는 것은 null). */
    private static String[] split(String text) {
        String ref = null;
        int hash = text.indexOf('#');
        if (hash >= 0) {
            ref = text.substring(hash + 1);
            text = text.substring(0, hash);
        }
        String query = null;
        int mark = text.indexOf('?');
        if (mark >= 0) {
            query = text.substring(mark + 1);
            text = text.substring(0, mark);
        }
        return new String[] {text, query, ref};
    }

    public String getProtocol() {
        return protocol;
    }

    public String getHost() {
        return host;
    }

    public int getPort() {
        return port;
    }

    public int getDefaultPort() {
        if ("http".equals(protocol)) {
            return 80;
        }
        if ("https".equals(protocol)) {
            return 443;
        }
        if ("ftp".equals(protocol)) {
            return 21;
        }
        return -1;
    }

    public String getAuthority() {
        return port < 0 ? host : host + ":" + port;
    }

    public String getPath() {
        return path;
    }

    public String getQuery() {
        return query;
    }

    public String getRef() {
        return ref;
    }

    public String getFile() {
        return query == null ? path : path + "?" + query;
    }

    public String getUserInfo() {
        return null;
    }

    public URLConnection openConnection(Proxy proxy) throws IOException {
        return openConnection();
    }

    public URLConnection openConnection() throws IOException {
        if ("https".equals(protocol)) {
            // 보안 연결도 같은 까닭으로 이어지지 않는다.
            return new javax.net.ssl.HttpsURLConnection(this) {
                public void disconnect() {
                }

                public boolean usingProxy() {
                    return false;
                }

                public void connect() throws IOException {
                    throw new UnknownHostException(
                            "Unable to resolve host \"" + URL.this.getHost() + "\"");
                }

                public String getCipherSuite() {
                    throw new IllegalStateException("connection not yet open");
                }

                public java.security.cert.Certificate[] getLocalCertificates() {
                    return null;
                }

                public java.security.cert.Certificate[] getServerCertificates()
                        throws javax.net.ssl.SSLPeerUnverifiedException {
                    throw new javax.net.ssl.SSLPeerUnverifiedException("connection not yet open");
                }
            };
        }
        return new HttpURLConnection(this) {
            public void disconnect() {
            }

            public boolean usingProxy() {
                return false;
            }

            public void connect() throws IOException {
                throw new UnknownHostException(
                        "Unable to resolve host \"" + URL.this.getHost() + "\"");
            }
        };
    }

    public InputStream openStream() throws IOException {
        return openConnection().getInputStream();
    }

    public Object getContent() throws IOException {
        return openConnection().getInputStream();
    }

    public String toExternalForm() {
        StringBuilder out = new StringBuilder(protocol).append(':');
        if (host.length() > 0 || "file".equals(protocol)) {
            out.append("//").append(getAuthority());
        }
        out.append(getFile());
        if (ref != null) {
            out.append('#').append(ref);
        }
        return out.toString();
    }

    public String toString() {
        return toExternalForm();
    }

    public boolean equals(Object o) {
        return o instanceof URL && toExternalForm().equals(((URL) o).toExternalForm());
    }

    public int hashCode() {
        return toExternalForm().hashCode();
    }
}
