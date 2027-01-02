/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.function;

/**
 * 람다로 쓰는 인터페이스. 메서드는 하나뿐이다: 요즘 자바에 있는 덧붙은 메서드(andThen 등)는
 * 없다.
 */
public interface IntBinaryOperator {
    int applyAsInt(int left, int right);
}
