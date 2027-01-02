/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package org.w3c.dom;

/** 이름으로 찾는 마디들 (요소의 속성들). */
public interface NamedNodeMap {
    Node getNamedItem(String name);

    Node item(int index);

    int getLength();
}
