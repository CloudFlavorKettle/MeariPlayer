/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.content.SharedPreferences;
import java.io.BufferedReader;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.io.Writer;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;

/**
 * 설정 저장소. 값은 메모리에 두고, commit()·apply() 때 앱 저장 폴더의
 * shared_prefs/이름.xml에 적는다. 파일은 안드로이드와 같은 모양의 XML이지만, 읽을 때는
 * 이 클래스가 쓴 모양만 알아듣는다.
 */
public final class SharedPreferencesImpl implements SharedPreferences {
    /** 같은 이름의 저장소는 한 객체다. */
    private static final HashMap<String, SharedPreferencesImpl> OPEN =
            new HashMap<String, SharedPreferencesImpl>();

    private final File file;
    private final HashMap<String, Object> values = new HashMap<String, Object>();
    private final ArrayList<OnSharedPreferenceChangeListener> listeners =
            new ArrayList<OnSharedPreferenceChangeListener>();

    private SharedPreferencesImpl(File file) {
        this.file = file;
        load();
    }

    /** Context.getSharedPreferences가 부른다. */
    public static SharedPreferences open(String name) {
        SharedPreferencesImpl found = OPEN.get(name);
        if (found == null) {
            found = new SharedPreferencesImpl(
                    new File(Host.dataDir() + "/shared_prefs/" + name + ".xml"));
            OPEN.put(name, found);
        }
        return found;
    }

    @Override
    public Map<String, ?> getAll() {
        return new HashMap<String, Object>(values);
    }

    @Override
    public String getString(String key, String defValue) {
        Object value = values.get(key);
        return value != null ? (String) value : defValue;
    }

    @Override
    @SuppressWarnings("unchecked")
    public Set<String> getStringSet(String key, Set<String> defValues) {
        Object value = values.get(key);
        return value != null ? (Set<String>) value : defValues;
    }

    @Override
    public int getInt(String key, int defValue) {
        Object value = values.get(key);
        return value != null ? (Integer) value : defValue;
    }

    @Override
    public long getLong(String key, long defValue) {
        Object value = values.get(key);
        return value != null ? (Long) value : defValue;
    }

    @Override
    public float getFloat(String key, float defValue) {
        Object value = values.get(key);
        return value != null ? (Float) value : defValue;
    }

    @Override
    public boolean getBoolean(String key, boolean defValue) {
        Object value = values.get(key);
        return value != null ? (Boolean) value : defValue;
    }

    @Override
    public boolean contains(String key) {
        return values.containsKey(key);
    }

    @Override
    public Editor edit() {
        return new EditorImpl();
    }

    @Override
    public void registerOnSharedPreferenceChangeListener(
            OnSharedPreferenceChangeListener listener) {
        if (!listeners.contains(listener)) {
            listeners.add(listener);
        }
    }

    @Override
    public void unregisterOnSharedPreferenceChangeListener(
            OnSharedPreferenceChangeListener listener) {
        listeners.remove(listener);
    }

    private final class EditorImpl implements Editor {
        /** 바꿀 값들. 값이 REMOVED면 지운다. */
        private final HashMap<String, Object> changes = new HashMap<String, Object>();
        private final Object removed = new Object();
        private boolean clear;

        private Editor put(String key, Object value) {
            changes.put(key, value == null ? removed : value);
            return this;
        }

        @Override
        public Editor putString(String key, String value) {
            return put(key, value);
        }

        @Override
        public Editor putStringSet(String key, Set<String> values) {
            return put(key, values == null ? null : new HashSet<String>(values));
        }

        @Override
        public Editor putInt(String key, int value) {
            return put(key, value);
        }

        @Override
        public Editor putLong(String key, long value) {
            return put(key, value);
        }

        @Override
        public Editor putFloat(String key, float value) {
            return put(key, value);
        }

        @Override
        public Editor putBoolean(String key, boolean value) {
            return put(key, value);
        }

        @Override
        public Editor remove(String key) {
            return put(key, null);
        }

        @Override
        public Editor clear() {
            clear = true;
            return this;
        }

        @Override
        public boolean commit() {
            ArrayList<String> changed = new ArrayList<String>();
            if (clear) {
                changed.addAll(values.keySet());
                values.clear();
                clear = false;
            }
            for (Map.Entry<String, Object> change : changes.entrySet()) {
                String key = change.getKey();
                Object value = change.getValue();
                if (value == removed) {
                    if (values.remove(key) != null && !changed.contains(key)) {
                        changed.add(key);
                    }
                } else if (!value.equals(values.put(key, value)) && !changed.contains(key)) {
                    changed.add(key);
                }
            }
            changes.clear();
            boolean saved = save();
            for (String key : changed) {
                for (OnSharedPreferenceChangeListener listener
                        : new ArrayList<OnSharedPreferenceChangeListener>(listeners)) {
                    listener.onSharedPreferenceChanged(SharedPreferencesImpl.this, key);
                }
            }
            return saved;
        }

        @Override
        public void apply() {
            commit();
        }
    }

    private static String escape(String text) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            switch (c) {
                case '&': out.append("&amp;"); break;
                case '<': out.append("&lt;"); break;
                case '>': out.append("&gt;"); break;
                case '"': out.append("&quot;"); break;
                case '\n': out.append("&#10;"); break;
                case '\r': out.append("&#13;"); break;
                default: out.append(c);
            }
        }
        return out.toString();
    }

    private static String unescape(String text) {
        if (text.indexOf('&') < 0) {
            return text;
        }
        StringBuilder out = new StringBuilder();
        int i = 0;
        while (i < text.length()) {
            char c = text.charAt(i);
            int end = c == '&' ? text.indexOf(';', i) : -1;
            if (end < 0) {
                out.append(c);
                i++;
                continue;
            }
            String name = text.substring(i + 1, end);
            if (name.equals("amp")) {
                out.append('&');
            } else if (name.equals("lt")) {
                out.append('<');
            } else if (name.equals("gt")) {
                out.append('>');
            } else if (name.equals("quot")) {
                out.append('"');
            } else if (name.equals("#10")) {
                out.append('\n');
            } else if (name.equals("#13")) {
                out.append('\r');
            } else {
                out.append(text, i, end + 1);
            }
            i = end + 1;
        }
        return out.toString();
    }

    private boolean save() {
        File dir = file.getParentFile();
        if (!dir.isDirectory() && !dir.mkdirs()) {
            return false;
        }
        StringBuilder out = new StringBuilder();
        out.append("<?xml version='1.0' encoding='utf-8' standalone='yes' ?>\n<map>\n");
        // 파일 내용이 실행할 때마다 달라지지 않게 이름 순서로 적는다.
        for (Map.Entry<String, Object> entry : new TreeMap<String, Object>(values).entrySet()) {
            String name = escape(entry.getKey());
            Object value = entry.getValue();
            if (value instanceof String) {
                out.append("    <string name=\"").append(name).append("\">")
                        .append(escape((String) value)).append("</string>\n");
            } else if (value instanceof Set) {
                out.append("    <set name=\"").append(name).append("\">\n");
                for (Object item : (Set<?>) value) {
                    out.append("        <string>").append(escape((String) item))
                            .append("</string>\n");
                }
                out.append("    </set>\n");
            } else {
                String kind = value instanceof Integer ? "int"
                        : value instanceof Long ? "long"
                        : value instanceof Float ? "float" : "boolean";
                out.append("    <").append(kind).append(" name=\"").append(name)
                        .append("\" value=\"").append(value).append("\" />\n");
            }
        }
        out.append("</map>\n");
        try {
            Writer writer = new OutputStreamWriter(new FileOutputStream(file), "UTF-8");
            try {
                writer.write(out.toString());
            } finally {
                writer.close();
            }
            return true;
        } catch (IOException e) {
            return false;
        }
    }

    /** 따옴표 안의 속성 값. */
    private static String attribute(String line, String name) {
        int start = line.indexOf(name + "=\"");
        if (start < 0) {
            return null;
        }
        start += name.length() + 2;
        int end = line.indexOf('"', start);
        return end < 0 ? null : unescape(line.substring(start, end));
    }

    /** 태그 사이의 글자: <string ...>여기</string>. */
    private static String body(String line) {
        int start = line.indexOf('>');
        int end = line.lastIndexOf("</");
        return start < 0 || end <= start ? "" : unescape(line.substring(start + 1, end));
    }

    private void load() {
        if (!file.isFile()) {
            return;
        }
        try {
            BufferedReader reader =
                    new BufferedReader(new InputStreamReader(new FileInputStream(file), "UTF-8"));
            try {
                String setName = null;
                HashSet<String> set = null;
                String line;
                while ((line = reader.readLine()) != null) {
                    line = line.trim();
                    String name = attribute(line, "name");
                    String value = attribute(line, "value");
                    if (set != null) {
                        if (line.startsWith("</set>")) {
                            values.put(setName, set);
                            set = null;
                        } else if (line.startsWith("<string>")) {
                            set.add(body(line));
                        }
                    } else if (name == null) {
                        continue;
                    } else if (line.startsWith("<set ")) {
                        setName = name;
                        set = new HashSet<String>();
                    } else if (line.startsWith("<string ")) {
                        values.put(name, body(line));
                    } else if (value == null) {
                        continue;
                    } else if (line.startsWith("<int ")) {
                        values.put(name, Integer.parseInt(value));
                    } else if (line.startsWith("<long ")) {
                        values.put(name, Long.parseLong(value));
                    } else if (line.startsWith("<float ")) {
                        values.put(name, Float.parseFloat(value));
                    } else if (line.startsWith("<boolean ")) {
                        values.put(name, value.equals("true"));
                    }
                }
            } finally {
                reader.close();
            }
        } catch (IOException e) {
            // 읽지 못하면 빈 저장소로 시작한다.
        } catch (NumberFormatException e) {
            // 숫자가 깨져 있으면 거기까지 읽은 것만 쓴다.
        }
    }
}
