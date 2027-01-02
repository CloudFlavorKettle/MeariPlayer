/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.logging;

import java.io.Serializable;

/** 기록의 무게. */
public class Level implements Serializable {
    public static final Level OFF = new Level("OFF", Integer.MAX_VALUE);
    public static final Level SEVERE = new Level("SEVERE", 1000);
    public static final Level WARNING = new Level("WARNING", 900);
    public static final Level INFO = new Level("INFO", 800);
    public static final Level CONFIG = new Level("CONFIG", 700);
    public static final Level FINE = new Level("FINE", 500);
    public static final Level FINER = new Level("FINER", 400);
    public static final Level FINEST = new Level("FINEST", 300);
    public static final Level ALL = new Level("ALL", Integer.MIN_VALUE);

    private static final Level[] KNOWN = {OFF, SEVERE, WARNING, INFO, CONFIG, FINE, FINER, FINEST, ALL};

    private final String name;
    private final int value;

    protected Level(String name, int level) {
        this(name, level, null);
    }

    protected Level(String name, int level, String resourceBundleName) {
        if (name == null) {
            throw new NullPointerException("name == null");
        }
        this.name = name;
        this.value = level;
    }

    public static Level parse(String name) throws IllegalArgumentException {
        if (name == null) {
            throw new NullPointerException("name == null");
        }
        for (int i = 0; i < KNOWN.length; i++) {
            if (KNOWN[i].name.equals(name)) {
                return KNOWN[i];
            }
        }
        try {
            int number = Integer.parseInt(name);
            for (int i = 0; i < KNOWN.length; i++) {
                if (KNOWN[i].value == number) {
                    return KNOWN[i];
                }
            }
            return new Level(name, number);
        } catch (NumberFormatException e) {
            throw new IllegalArgumentException("Bad level \"" + name + "\"");
        }
    }

    public String getName() {
        return name;
    }

    public String getLocalizedName() {
        return name;
    }

    public String getResourceBundleName() {
        return null;
    }

    public final int intValue() {
        return value;
    }

    @Override
    public boolean equals(Object o) {
        return o instanceof Level && ((Level) o).value == value;
    }

    @Override
    public int hashCode() {
        return value;
    }

    @Override
    public final String toString() {
        return name;
    }
}
