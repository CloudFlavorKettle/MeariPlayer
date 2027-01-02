/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package org.xml.sax;

import java.io.IOException;

/** 문서 밖의 것(DTD 등)을 어디서 읽을지 정하는 것. 메아리는 문서 밖의 것을 읽지 않아 부르지 않는다. */
public interface EntityResolver {
    InputSource resolveEntity(String publicId, String systemId) throws SAXException, IOException;
}
