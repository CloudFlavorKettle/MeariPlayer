/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.xml;

import java.io.IOException;
import javax.xml.parsers.DocumentBuilder;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Document;
import org.w3c.dom.Node;
import org.xml.sax.InputSource;
import org.xml.sax.SAXException;
import org.xml.sax.SAXParseException;
import org.xmlpull.v1.XmlPullParser;
import org.xmlpull.v1.XmlPullParserException;

/**
 * XML을 문서(마디들의 나무)로 읽는다. 글을 요소의 차례로 읽는 일은 가져온 kXML 파서가 하고,
 * 여기서는 그것으로 나무를 짓는다. 이름 공간은 가리지 않고(접두어까지가 이름이다), 문서 형식
 * 선언(DTD)은 읽지 않는다.
 */
public final class DomFactory extends DocumentBuilderFactory {
    @Override
    public DocumentBuilder newDocumentBuilder() {
        final boolean keepComments = !isIgnoringComments();
        return new DocumentBuilder() {
            @Override
            public Document newDocument() {
                return new DomNode(Node.DOCUMENT_NODE, "#document", null, null);
            }

            @Override
            public Document parse(InputSource source) throws SAXException, IOException {
                if (source == null) {
                    throw new IllegalArgumentException("InputSource cannot be null");
                }
                return read(source, keepComments);
            }
        };
    }

    private static Document read(InputSource source, boolean keepComments)
            throws SAXException, IOException {
        XmlPullParser parser = new org.kxml2.io.KXmlParser();
        DomNode document = new DomNode(Node.DOCUMENT_NODE, "#document", null, null);
        try {
            if (source.getCharacterStream() != null) {
                parser.setInput(source.getCharacterStream());
            } else if (source.getByteStream() != null) {
                parser.setInput(source.getByteStream(), source.getEncoding());
            } else {
                throw new IOException("메아리는 주소로 XML을 읽지 못합니다: " + source.getSystemId());
            }
            DomNode current = document;
            while (true) {
                int token = parser.nextToken();
                if (token == XmlPullParser.END_DOCUMENT) {
                    break;
                }
                switch (token) {
                    case XmlPullParser.START_TAG: {
                        DomNode element =
                                new DomNode(Node.ELEMENT_NODE, parser.getName(), null, document);
                        for (int i = 0; i < parser.getAttributeCount(); i++) {
                            element.setAttribute(parser.getAttributeName(i),
                                    parser.getAttributeValue(i));
                        }
                        current.appendChild(element);
                        current = element;
                        break;
                    }
                    case XmlPullParser.END_TAG:
                        if (current.getParentNode() != null) {
                            current = (DomNode) current.getParentNode();
                        }
                        break;
                    case XmlPullParser.TEXT:
                    case XmlPullParser.ENTITY_REF:
                    case XmlPullParser.IGNORABLE_WHITESPACE: {
                        String text = parser.getText();
                        // 맨 바깥(요소 밖)의 글은 문서에 담지 않는다.
                        if (current != document && text != null && text.length() > 0) {
                            Node last = current.getLastChild();
                            if (last != null && last.getNodeType() == Node.TEXT_NODE) {
                                last.setNodeValue(last.getNodeValue() + text);
                            } else {
                                current.appendChild(
                                        new DomNode(Node.TEXT_NODE, "#text", text, document));
                            }
                        }
                        break;
                    }
                    case XmlPullParser.CDSECT:
                        if (current != document) {
                            current.appendChild(new DomNode(Node.CDATA_SECTION_NODE,
                                    "#cdata-section", parser.getText(), document));
                        }
                        break;
                    case XmlPullParser.COMMENT:
                        if (keepComments) {
                            current.appendChild(new DomNode(Node.COMMENT_NODE, "#comment",
                                    parser.getText(), document));
                        }
                        break;
                    default:
                        break;
                }
            }
        } catch (XmlPullParserException e) {
            throw new SAXParseException(e.getMessage(), null, null, e.getLineNumber(),
                    e.getColumnNumber());
        }
        if (document.getDocumentElement() == null) {
            throw new SAXParseException("요소가 하나도 없습니다", null, null, -1, -1);
        }
        return document;
    }
}
