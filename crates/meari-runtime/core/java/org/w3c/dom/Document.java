/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package org.w3c.dom;

/** XML 문서 전체. */
public interface Document extends Node {
    Element getDocumentElement();

    Element createElement(String tagName) throws DOMException;

    Text createTextNode(String data);

    Comment createComment(String data);

    NodeList getElementsByTagName(String tagname);

    /** 메아리는 문서 형식 선언(DTD)을 읽지 않아서 번호(ID)인 속성을 모른다: 언제나 null. */
    Element getElementById(String elementId);
}
