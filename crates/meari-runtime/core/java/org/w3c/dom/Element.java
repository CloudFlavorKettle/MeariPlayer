/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package org.w3c.dom;

/** XML의 요소. */
public interface Element extends Node {
    String getTagName();

    /** 속성의 값. 없으면 빈 글. */
    String getAttribute(String name);

    void setAttribute(String name, String value) throws DOMException;

    void removeAttribute(String name) throws DOMException;

    Attr getAttributeNode(String name);

    boolean hasAttribute(String name);

    /** 이 요소 아래의 그 이름의 요소들 ("*"이면 모두), 문서에 적힌 차례로. */
    NodeList getElementsByTagName(String name);
}
