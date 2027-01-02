/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.io.OutputStreamWriter;
import java.io.PrintStream;
import java.io.PrintWriter;
import java.io.Reader;
import java.io.Writer;

/**
 * 이름과 값의 묶음 (둘 다 글). "이름=값" 줄들로 된 글로 읽고 쓴다. XML로 읽고 쓰기
 * (loadFromXML·storeToXML)는 없다.
 */
public class Properties extends Hashtable<Object, Object> {
    private static final long serialVersionUID = 4112578634029874840L;

    protected Properties defaults;

    public Properties() {
    }

    public Properties(Properties properties) {
        defaults = properties;
    }

    public String getProperty(String name) {
        Object result = super.get(name);
        String property = result instanceof String ? (String) result : null;
        if (property == null && defaults != null) {
            property = defaults.getProperty(name);
        }
        return property;
    }

    public String getProperty(String name, String defaultValue) {
        String property = getProperty(name);
        return property == null ? defaultValue : property;
    }

    public Object setProperty(String name, String value) {
        return put(name, value);
    }

    public Enumeration<?> propertyNames() {
        Hashtable<Object, Object> all = new Hashtable<Object, Object>();
        collect(all, false);
        return all.keys();
    }

    public Set<String> stringPropertyNames() {
        Hashtable<Object, Object> all = new Hashtable<Object, Object>();
        collect(all, true);
        HashSet<String> names = new HashSet<String>();
        for (Object key : all.keySet()) {
            names.add((String) key);
        }
        return Collections.unmodifiableSet(names);
    }

    private void collect(Hashtable<Object, Object> into, boolean stringsOnly) {
        if (defaults != null) {
            defaults.collect(into, stringsOnly);
        }
        for (Map.Entry<Object, Object> entry : entrySet()) {
            if (!stringsOnly
                    || (entry.getKey() instanceof String && entry.getValue() instanceof String)) {
                into.put(entry.getKey(), entry.getValue());
            }
        }
    }

    public void list(PrintStream out) {
        out.println("-- listing properties --");
        for (String name : stringPropertyNames()) {
            out.println(name + "=" + getProperty(name));
        }
    }

    public void list(PrintWriter out) {
        out.println("-- listing properties --");
        for (String name : stringPropertyNames()) {
            out.println(name + "=" + getProperty(name));
        }
    }

    public synchronized void load(InputStream in) throws IOException {
        if (in == null) {
            throw new NullPointerException("in == null");
        }
        load(new InputStreamReader(in, "ISO-8859-1"));
    }

    /** 줄마다 "이름=값"(또는 ":"이나 빈칸으로 나눈 것). #과 !로 시작하는 줄은 설명이다. */
    public synchronized void load(Reader in) throws IOException {
        if (in == null) {
            throw new NullPointerException("in == null");
        }
        BufferedReader reader = new BufferedReader(in);
        String line;
        while ((line = reader.readLine()) != null) {
            int start = skipBlank(line, 0);
            if (start == line.length() || line.charAt(start) == '#' || line.charAt(start) == '!') {
                continue;
            }
            // 줄 끝의 역빗금(홀수 개)은 다음 줄로 이어진다는 뜻이다.
            StringBuilder whole = new StringBuilder(line.substring(start));
            while (endsWithOddBackslashes(whole)) {
                whole.setLength(whole.length() - 1);
                String next = reader.readLine();
                if (next == null) {
                    break;
                }
                whole.append(next.substring(skipBlank(next, 0)));
            }
            String text = whole.toString();
            int at = 0;
            StringBuilder key = new StringBuilder();
            while (at < text.length()) {
                char c = text.charAt(at);
                if (c == '\\' && at + 1 < text.length()) {
                    at = unescape(text, at, key);
                    continue;
                }
                if (c == '=' || c == ':' || isBlank(c)) {
                    break;
                }
                key.append(c);
                at++;
            }
            at = skipBlank(text, at);
            if (at < text.length() && (text.charAt(at) == '=' || text.charAt(at) == ':')) {
                at = skipBlank(text, at + 1);
            }
            StringBuilder value = new StringBuilder();
            while (at < text.length()) {
                char c = text.charAt(at);
                if (c == '\\' && at + 1 < text.length()) {
                    at = unescape(text, at, value);
                    continue;
                }
                value.append(c);
                at++;
            }
            put(key.toString(), value.toString());
        }
    }

    private static boolean isBlank(char c) {
        return c == ' ' || c == '\t' || c == '\f';
    }

    private static int skipBlank(String text, int at) {
        while (at < text.length() && isBlank(text.charAt(at))) {
            at++;
        }
        return at;
    }

    private static boolean endsWithOddBackslashes(StringBuilder text) {
        int count = 0;
        for (int i = text.length() - 1; i >= 0 && text.charAt(i) == '\\'; i--) {
            count++;
        }
        return count % 2 == 1;
    }

    /** text의 at에 있는 역빗금 표기 하나를 풀어 out에 붙이고, 그다음 자리를 돌려준다. */
    private static int unescape(String text, int at, StringBuilder out) {
        char c = text.charAt(at + 1);
        switch (c) {
            case 'n':
                out.append('\n');
                return at + 2;
            case 't':
                out.append('\t');
                return at + 2;
            case 'r':
                out.append('\r');
                return at + 2;
            case 'f':
                out.append('\f');
                return at + 2;
            case 'u':
                if (at + 6 <= text.length()) {
                    try {
                        out.append((char) Integer.parseInt(text.substring(at + 2, at + 6), 16));
                        return at + 6;
                    } catch (NumberFormatException e) {
                        throw new IllegalArgumentException("Invalid Unicode sequence: illegal character");
                    }
                }
                throw new IllegalArgumentException("Invalid Unicode sequence: expected format \\uxxxx");
            default:
                out.append(c);
                return at + 2;
        }
    }

    @Deprecated
    public void save(OutputStream out, String comment) {
        try {
            store(out, comment);
        } catch (IOException e) {
            // 옛 메서드는 실패를 알리지 않는다.
        }
    }

    public synchronized void store(OutputStream out, String comment) throws IOException {
        store(new OutputStreamWriter(out, "ISO-8859-1"), comment, true);
    }

    public synchronized void store(Writer writer, String comment) throws IOException {
        store(writer, comment, false);
    }

    private void store(Writer writer, String comment, boolean ascii) throws IOException {
        StringBuilder out = new StringBuilder();
        if (comment != null) {
            out.append('#').append(comment.replace("\n", "\n#")).append('\n');
        }
        out.append('#').append(new Date().toString()).append('\n');
        for (Map.Entry<Object, Object> entry : entrySet()) {
            escape(out, (String) entry.getKey(), true, ascii);
            out.append('=');
            escape(out, (String) entry.getValue(), false, ascii);
            out.append('\n');
        }
        writer.write(out.toString());
        writer.flush();
    }

    private static void escape(StringBuilder out, String text, boolean key, boolean ascii) {
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (c == '\t') {
                out.append("\\t");
            } else if (c == '\n') {
                out.append("\\n");
            } else if (c == '\f') {
                out.append("\\f");
            } else if (c == '\r') {
                out.append("\\r");
            } else if (c == '\\' || c == '#' || c == '!' || c == '=' || c == ':'
                    || (c == ' ' && (key || i == 0))) {
                out.append('\\').append(c);
            } else if (ascii && (c < 0x20 || c > 0x7e)) {
                String hex = Integer.toHexString(c);
                out.append("\\u");
                for (int k = hex.length(); k < 4; k++) {
                    out.append('0');
                }
                out.append(hex);
            } else {
                out.append(c);
            }
        }
    }

    public synchronized void loadFromXML(InputStream in) throws IOException {
        throw new UnsupportedOperationException("Properties.loadFromXML (메아리에 없음)");
    }

    public void storeToXML(OutputStream os, String comment) throws IOException {
        throw new UnsupportedOperationException("Properties.storeToXML (메아리에 없음)");
    }

    public synchronized void storeToXML(OutputStream os, String comment, String encoding)
            throws IOException {
        throw new UnsupportedOperationException("Properties.storeToXML (메아리에 없음)");
    }
}
