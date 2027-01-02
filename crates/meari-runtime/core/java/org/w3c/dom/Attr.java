/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package org.w3c.dom;

/** 요소의 속성 하나. */
public interface Attr extends Node {
    String getName();

    String getValue();

    void setValue(String value) throws DOMException;

    Element getOwnerElement();
}
