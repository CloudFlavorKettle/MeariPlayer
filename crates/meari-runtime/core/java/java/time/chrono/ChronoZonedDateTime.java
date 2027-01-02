/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time.chrono;

import java.time.Instant;
import java.time.temporal.Temporal;

/** 시간대가 붙은 날짜와 시각. 메아리에는 보통 달력(ZonedDateTime)뿐이다. */
public interface ChronoZonedDateTime<D extends ChronoLocalDate>
        extends Temporal, Comparable<ChronoZonedDateTime<?>> {
    long toEpochSecond();

    Instant toInstant();

    boolean isBefore(ChronoZonedDateTime<?> other);

    boolean isAfter(ChronoZonedDateTime<?> other);

    boolean isEqual(ChronoZonedDateTime<?> other);
}
