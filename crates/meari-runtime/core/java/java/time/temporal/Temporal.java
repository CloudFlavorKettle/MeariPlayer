/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time.temporal;

/** 더하고 뺄 수 있는 날짜·시각 값. */
public interface Temporal extends TemporalAccessor {
    Temporal plus(long amount, TemporalUnit unit);

    Temporal minus(long amount, TemporalUnit unit);

    long until(Temporal end, TemporalUnit unit);
}
