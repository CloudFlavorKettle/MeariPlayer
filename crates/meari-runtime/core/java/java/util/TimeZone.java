/*
 * 메아리 플레이어가 직접 쓴 파일 (Apache-2.0). 공개된 API 설명과, 이 클래스를 쓰는 쪽이
 * 기대하는 모양에 맞춰 새로 썼다. AOSP의 것은 기계어 라이브러리(ICU, 시간대 자료)에 기대어
 * 쓸 수 없다.
 */
package java.util;

import java.io.Serializable;

/**
 * 시간대. 메아리에는 세계의 시간대 자료가 없다. 아는 것은 이 컴퓨터의 시간대(윈도우에 묻는다),
 * UTC·GMT와 "GMT+09:00" 꼴, 그리고 여름 시간이 없는 몇 곳의 이름뿐이다. 모르는 이름은
 * 자바의 규칙대로 GMT가 된다.
 */
public abstract class TimeZone implements Serializable, Cloneable {
    private static final long serialVersionUID = 3581463369166924961L;

    public static final int SHORT = 0;
    public static final int LONG = 1;

    /** 여름 시간이 없어서 이름과 차이만으로 알 수 있는 곳들 (분). */
    private static final String[] FIXED_NAMES = {
        "Asia/Seoul", "Asia/Tokyo", "Asia/Shanghai", "Asia/Hong_Kong", "Asia/Singapore",
        "Asia/Taipei", "Asia/Manila", "Asia/Bangkok", "Asia/Jakarta", "Asia/Ho_Chi_Minh",
        "Asia/Kolkata", "Asia/Calcutta", "Asia/Dubai", "Asia/Karachi", "Asia/Dhaka",
        "Europe/Moscow", "Europe/Istanbul", "Africa/Johannesburg", "Africa/Lagos",
        "Africa/Nairobi", "America/Argentina/Buenos_Aires", "America/Bogota", "America/Lima",
        "Pacific/Honolulu", "Australia/Brisbane", "Australia/Perth",
    };
    private static final int[] FIXED_MINUTES = {
        540, 540, 480, 480, 480,
        480, 480, 420, 420, 420,
        330, 330, 240, 300, 360,
        180, 180, 120, 60,
        180, -180, -300, -300,
        -600, 600, 480,
    };

    private static TimeZone defaultTimeZone;

    private String id;

    public TimeZone() {
    }

    /** 이 컴퓨터의 시간대에서, 그 시각(1970년부터의 밀리초)의 UTC와의 차이(밀리초). */
    static native int systemOffset(long utcMillis);

    public static synchronized TimeZone getDefault() {
        if (defaultTimeZone == null) {
            defaultTimeZone = new SystemTimeZone();
        }
        return (TimeZone) defaultTimeZone.clone();
    }

    public static synchronized void setDefault(TimeZone timeZone) {
        defaultTimeZone = timeZone != null ? (TimeZone) timeZone.clone() : null;
    }

    public static synchronized TimeZone getTimeZone(String id) {
        if (id == null) {
            throw new NullPointerException("id == null");
        }
        if (id.equals("UTC") || id.equals("GMT") || id.equals("Etc/UTC") || id.equals("Etc/GMT")
                || id.equals("Z") || id.equals("Zulu") || id.equals("Universal")) {
            return new SimpleTimeZone(0, id.equals("GMT") ? "GMT" : "UTC");
        }
        for (int i = 0; i < FIXED_NAMES.length; i++) {
            if (FIXED_NAMES[i].equals(id)) {
                return new SimpleTimeZone(FIXED_MINUTES[i] * 60000, id);
            }
        }
        TimeZone system = getDefault();
        if (id.equals(system.getID())) {
            return system;
        }
        TimeZone custom = customTimeZone(id);
        if (custom != null) {
            return custom;
        }
        dev.meari.android.Host.notice(
                "TimeZone.getTimeZone(\"" + id + "\") (시간대 자료가 없어 GMT로 대답함)");
        return new SimpleTimeZone(0, "GMT");
    }

    /** "GMT+9", "GMT-03:30", "GMT+0900" 꼴. 아니면 null. */
    private static TimeZone customTimeZone(String id) {
        if (id.length() < 5 || !id.startsWith("GMT")) {
            return null;
        }
        char sign = id.charAt(3);
        if (sign != '+' && sign != '-') {
            return null;
        }
        String rest = id.substring(4);
        int hours;
        int minutes = 0;
        try {
            int colon = rest.indexOf(':');
            if (colon >= 0) {
                hours = Integer.parseInt(rest.substring(0, colon));
                minutes = Integer.parseInt(rest.substring(colon + 1));
            } else if (rest.length() > 2) {
                hours = Integer.parseInt(rest.substring(0, rest.length() - 2));
                minutes = Integer.parseInt(rest.substring(rest.length() - 2));
            } else {
                hours = Integer.parseInt(rest);
            }
        } catch (NumberFormatException e) {
            return null;
        }
        if (hours < 0 || hours > 23 || minutes < 0 || minutes > 59) {
            return null;
        }
        int offset = (hours * 60 + minutes) * 60000;
        if (sign == '-') {
            offset = -offset;
        }
        return new SimpleTimeZone(offset, createGmtOffsetString(true, true, offset));
    }

    /** "GMT+09:00", "+0900" 같은 글. (SimpleDateFormat이 쓴다.) */
    public static String createGmtOffsetString(boolean includeGmt,
            boolean includeMinuteSeparator, int offsetMillis) {
        int offsetMinutes = offsetMillis / 60000;
        char sign = '+';
        if (offsetMinutes < 0) {
            sign = '-';
            offsetMinutes = -offsetMinutes;
        }
        StringBuilder builder = new StringBuilder(9);
        if (includeGmt) {
            builder.append("GMT");
        }
        builder.append(sign);
        appendNumber(builder, 2, offsetMinutes / 60);
        if (includeMinuteSeparator) {
            builder.append(':');
        }
        appendNumber(builder, 2, offsetMinutes % 60);
        return builder.toString();
    }

    private static void appendNumber(StringBuilder builder, int count, int value) {
        String string = Integer.toString(value);
        for (int i = 0; i < count - string.length(); i++) {
            builder.append('0');
        }
        builder.append(string);
    }

    public static synchronized String[] getAvailableIDs() {
        String[] ids = new String[FIXED_NAMES.length + 2];
        ids[0] = "GMT";
        ids[1] = "UTC";
        System.arraycopy(FIXED_NAMES, 0, ids, 2, FIXED_NAMES.length);
        return ids;
    }

    public static synchronized String[] getAvailableIDs(int offsetMillis) {
        ArrayList<String> ids = new ArrayList<String>();
        if (offsetMillis == 0) {
            ids.add("GMT");
            ids.add("UTC");
        }
        for (int i = 0; i < FIXED_NAMES.length; i++) {
            if (FIXED_MINUTES[i] * 60000 == offsetMillis) {
                ids.add(FIXED_NAMES[i]);
            }
        }
        return ids.toArray(new String[ids.size()]);
    }

    @Override
    public Object clone() {
        try {
            return super.clone();
        } catch (CloneNotSupportedException e) {
            throw new AssertionError(e);
        }
    }

    public String getID() {
        return id;
    }

    public void setID(String id) {
        if (id == null) {
            throw new NullPointerException("id == null");
        }
        this.id = id;
    }

    public final String getDisplayName() {
        return getDisplayName(false, LONG, Locale.getDefault());
    }

    public final String getDisplayName(Locale locale) {
        return getDisplayName(false, LONG, locale);
    }

    public final String getDisplayName(boolean daylightTime, int style) {
        return getDisplayName(daylightTime, style, Locale.getDefault());
    }

    /** 시간대의 이름. 이름 자료가 없어서 언제나 "GMT+09:00" 꼴이다. */
    public String getDisplayName(boolean daylightTime, int style, Locale locale) {
        if (style != SHORT && style != LONG) {
            throw new IllegalArgumentException("Bad style: " + style);
        }
        int offset = getRawOffset();
        if (daylightTime) {
            offset += getDSTSavings();
        }
        if (offset == 0) {
            return "GMT";
        }
        return createGmtOffsetString(true, true, offset);
    }

    public int getDSTSavings() {
        return useDaylightTime() ? 3600000 : 0;
    }

    public int getOffset(long time) {
        if (inDaylightTime(new Date(time))) {
            return getRawOffset() + getDSTSavings();
        }
        return getRawOffset();
    }

    public abstract int getOffset(int era, int year, int month, int day, int dayOfWeek,
            int timeOfDayMillis);

    public abstract int getRawOffset();

    public abstract void setRawOffset(int offsetMillis);

    public abstract boolean inDaylightTime(Date time);

    public abstract boolean useDaylightTime();

    public boolean hasSameRules(TimeZone timeZone) {
        if (timeZone == null) {
            return false;
        }
        return getRawOffset() == timeZone.getRawOffset();
    }
}
