/*
 * 메아리 플레이어가 직접 쓴 파일 (Apache-2.0). 공개된 API 설명과, 이 클래스를 쓰는 쪽이
 * 기대하는 모양에 맞춰 새로 썼다. AOSP의 것은 기계어 라이브러리(ICU, 시간대 자료)에 기대어
 * 쓸 수 없다.
 */
package java.util;

/**
 * 이 컴퓨터의 시간대. 어느 시각에 UTC와 얼마나 차이 나는지를 런타임(윈도우)에 묻는다.
 * 시간대의 이름은 알 수 없어서 "GMT+09:00" 꼴로 부른다. 손으로 돌리는 시계에서는 UTC다.
 */
final class SystemTimeZone extends TimeZone {
    private static final long serialVersionUID = 1L;

    /** 여름 시간이 아닐 때의 차이: 올해 1월과 7월의 차이 가운데 작은 쪽. */
    private final int rawOffset;
    private final boolean daylight;

    SystemTimeZone() {
        long now = System.currentTimeMillis();
        long half = 182L * 24 * 60 * 60 * 1000;
        int a = systemOffset(now);
        int b = systemOffset(now + half);
        rawOffset = Math.min(a, b);
        daylight = a != b;
        setID(rawOffset == 0 && !daylight
                ? "UTC" : createGmtOffsetString(true, true, rawOffset));
    }

    @Override
    public int getOffset(long time) {
        return systemOffset(time);
    }

    @Override
    public int getOffset(int era, int year, int month, int day, int dayOfWeek,
            int timeOfDayMillis) {
        if (!daylight) {
            return rawOffset;
        }
        // 그 날짜의 시각을 어림해(표준 시간으로 보고) 그때의 차이를 묻는다.
        GregorianCalendar utc = new GregorianCalendar(new SimpleTimeZone(0, "UTC"));
        utc.clear();
        utc.set(Calendar.ERA, era);
        utc.set(year, month, day);
        long millis = utc.getTimeInMillis() + timeOfDayMillis - rawOffset;
        return systemOffset(millis);
    }

    @Override
    public int getRawOffset() {
        return rawOffset;
    }

    @Override
    public void setRawOffset(int offsetMillis) {
        throw new UnsupportedOperationException("이 컴퓨터의 시간대는 바꿀 수 없습니다");
    }

    @Override
    public boolean inDaylightTime(Date time) {
        return daylight && systemOffset(time.getTime()) != rawOffset;
    }

    @Override
    public boolean useDaylightTime() {
        return daylight;
    }

    @Override
    public boolean hasSameRules(TimeZone timeZone) {
        return timeZone instanceof SystemTimeZone;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof SystemTimeZone;
    }

    @Override
    public int hashCode() {
        return rawOffset;
    }
}
