/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time.temporal;

import java.time.Duration;

/** 시간의 단위. */
public interface TemporalUnit {
    Duration getDuration();

    boolean isDateBased();

    boolean isTimeBased();

    long between(Temporal start, Temporal end);
}
