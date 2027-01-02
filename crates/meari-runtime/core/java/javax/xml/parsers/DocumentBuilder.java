/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package javax.xml.parsers;

import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import org.w3c.dom.Document;
import org.xml.sax.InputSource;
import org.xml.sax.SAXException;

/** XML을 문서(마디들의 나무)로 읽는 것. */
public abstract class DocumentBuilder {
    protected DocumentBuilder() {
    }

    public abstract Document parse(InputSource source) throws SAXException, IOException;

    /** 빈 문서. */
    public abstract Document newDocument();

    public Document parse(InputStream stream) throws SAXException, IOException {
        if (stream == null) {
            throw new IllegalArgumentException("InputStream cannot be null");
        }
        return parse(new InputSource(stream));
    }

    public Document parse(InputStream stream, String systemId) throws SAXException, IOException {
        return parse(stream);
    }

    public Document parse(File file) throws SAXException, IOException {
        if (file == null) {
            throw new IllegalArgumentException("File cannot be null");
        }
        InputStream in = new FileInputStream(file);
        try {
            return parse(new InputSource(in));
        } finally {
            in.close();
        }
    }

    public Document parse(String uri) throws SAXException, IOException {
        throw new IOException("메아리는 주소로 XML을 읽지 못합니다: " + uri);
    }

    /** 문제를 듣는 것: 문법이 틀리면 예외를 던질 뿐이라 부르지 않는다. */
    public void setErrorHandler(org.xml.sax.ErrorHandler handler) {
    }

    /** 문서 밖의 것을 읽지 않아서 부르지 않는다. */
    public void setEntityResolver(org.xml.sax.EntityResolver resolver) {
    }

    public boolean isNamespaceAware() {
        return false;
    }

    public boolean isValidating() {
        return false;
    }

    public void reset() {
    }
}
