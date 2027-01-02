/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package org.w3c.dom;

/** 글로 된 마디 (글, 주석). */
public interface CharacterData extends Node {
    String getData() throws DOMException;

    void setData(String data) throws DOMException;

    int getLength();
}
