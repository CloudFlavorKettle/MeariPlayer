/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.xml;

import java.util.ArrayList;
import org.w3c.dom.Attr;
import org.w3c.dom.CDATASection;
import org.w3c.dom.Comment;
import org.w3c.dom.DOMException;
import org.w3c.dom.Document;
import org.w3c.dom.Element;
import org.w3c.dom.NamedNodeMap;
import org.w3c.dom.Node;
import org.w3c.dom.NodeList;
import org.w3c.dom.Text;

/**
 * XML 문서의 마디. 종류(요소, 글, 주석, 속성, 문서)를 한 클래스가 모두 맡는다: 종류마다의
 * 인터페이스를 다 구현하고, 종류에 맞지 않는 물음에는 null이나 빈 것으로 답한다.
 */
public class DomNode implements Element, Text, CDATASection, Comment, Attr, Document {
    /** 마디들의 목록이자 속성들의 묶음. */
    static final class Items implements NodeList, NamedNodeMap {
        final ArrayList<DomNode> nodes = new ArrayList<DomNode>();

        @Override
        public Node item(int index) {
            return index >= 0 && index < nodes.size() ? nodes.get(index) : null;
        }

        @Override
        public int getLength() {
            return nodes.size();
        }

        @Override
        public Node getNamedItem(String name) {
            for (int i = 0; i < nodes.size(); i++) {
                if (nodes.get(i).name.equals(name)) {
                    return nodes.get(i);
                }
            }
            return null;
        }
    }

    private final short type;
    private String name;
    private String value;
    private DomNode parent;
    private DomNode owner;
    final Items children = new Items();
    final Items attributes = new Items();

    DomNode(short type, String name, String value, DomNode owner) {
        this.type = type;
        this.name = name;
        this.value = value;
        this.owner = owner;
    }

    // ----- Node -----

    @Override
    public String getNodeName() {
        return name;
    }

    @Override
    public String getNodeValue() {
        return type == ELEMENT_NODE || type == DOCUMENT_NODE ? null : value;
    }

    @Override
    public void setNodeValue(String nodeValue) {
        if (type != ELEMENT_NODE && type != DOCUMENT_NODE) {
            value = nodeValue;
        }
    }

    @Override
    public short getNodeType() {
        return type;
    }

    @Override
    public Node getParentNode() {
        return type == ATTRIBUTE_NODE ? null : parent;
    }

    @Override
    public NodeList getChildNodes() {
        return children;
    }

    @Override
    public Node getFirstChild() {
        return children.nodes.isEmpty() ? null : children.nodes.get(0);
    }

    @Override
    public Node getLastChild() {
        int count = children.nodes.size();
        return count == 0 ? null : children.nodes.get(count - 1);
    }

    private Node sibling(int step) {
        if (parent == null || type == ATTRIBUTE_NODE) {
            return null;
        }
        ArrayList<DomNode> all = parent.children.nodes;
        int at = all.indexOf(this) + step;
        return at >= 0 && at < all.size() ? all.get(at) : null;
    }

    @Override
    public Node getPreviousSibling() {
        return sibling(-1);
    }

    @Override
    public Node getNextSibling() {
        return sibling(1);
    }

    @Override
    public NamedNodeMap getAttributes() {
        return type == ELEMENT_NODE ? attributes : null;
    }

    @Override
    public Document getOwnerDocument() {
        return type == DOCUMENT_NODE ? null : owner;
    }

    private DomNode mine(Node node) {
        if (!(node instanceof DomNode)) {
            throw new DOMException(DOMException.WRONG_DOCUMENT_ERR, "다른 문서의 마디입니다");
        }
        DomNode child = (DomNode) node;
        if (child.type == ATTRIBUTE_NODE || child.type == DOCUMENT_NODE) {
            throw new DOMException(DOMException.HIERARCHY_REQUEST_ERR, "자식이 될 수 없는 마디입니다");
        }
        for (DomNode up = this; up != null; up = up.parent) {
            if (up == child) {
                throw new DOMException(DOMException.HIERARCHY_REQUEST_ERR, "자기 안에 넣을 수 없습니다");
            }
        }
        return child;
    }

    @Override
    public Node insertBefore(Node newChild, Node refChild) {
        if (refChild == null) {
            return appendChild(newChild);
        }
        DomNode child = mine(newChild);
        if (child.parent != null) {
            child.parent.children.nodes.remove(child);
        }
        int at = children.nodes.indexOf(refChild);
        if (at < 0) {
            throw new DOMException(DOMException.NOT_FOUND_ERR, "그런 자식이 없습니다");
        }
        children.nodes.add(at, child);
        child.parent = this;
        return child;
    }

    @Override
    public Node replaceChild(Node newChild, Node oldChild) {
        insertBefore(newChild, oldChild);
        return removeChild(oldChild);
    }

    @Override
    public Node removeChild(Node oldChild) {
        if (!children.nodes.remove(oldChild)) {
            throw new DOMException(DOMException.NOT_FOUND_ERR, "그런 자식이 없습니다");
        }
        ((DomNode) oldChild).parent = null;
        return oldChild;
    }

    @Override
    public Node appendChild(Node newChild) {
        DomNode child = mine(newChild);
        if (child.parent != null) {
            child.parent.children.nodes.remove(child);
        }
        children.nodes.add(child);
        child.parent = this;
        return child;
    }

    @Override
    public boolean hasChildNodes() {
        return !children.nodes.isEmpty();
    }

    @Override
    public Node cloneNode(boolean deep) {
        DomNode copy = new DomNode(type, name, value, owner);
        for (int i = 0; i < attributes.nodes.size(); i++) {
            DomNode attribute = attributes.nodes.get(i);
            copy.setAttribute(attribute.name, attribute.value);
        }
        if (deep) {
            for (int i = 0; i < children.nodes.size(); i++) {
                copy.appendChild(children.nodes.get(i).cloneNode(true));
            }
        }
        return copy;
    }

    /** 이웃한 글 마디들을 하나로 합치고 빈 글 마디를 없앤다. */
    @Override
    public void normalize() {
        ArrayList<DomNode> all = children.nodes;
        for (int i = 0; i < all.size(); i++) {
            DomNode child = all.get(i);
            if (child.type != TEXT_NODE) {
                child.normalize();
                continue;
            }
            while (i + 1 < all.size() && all.get(i + 1).type == TEXT_NODE) {
                child.value = child.value + all.remove(i + 1).value;
            }
            if (child.value.length() == 0) {
                all.remove(i--);
            }
        }
    }

    @Override
    public String getNamespaceURI() {
        return null;
    }

    @Override
    public String getPrefix() {
        return null;
    }

    @Override
    public String getLocalName() {
        return null;
    }

    @Override
    public boolean hasAttributes() {
        return !attributes.nodes.isEmpty();
    }

    @Override
    public String getTextContent() {
        if (type != ELEMENT_NODE && type != DOCUMENT_NODE) {
            return value;
        }
        if (type == DOCUMENT_NODE) {
            return null;
        }
        StringBuilder out = new StringBuilder();
        collectText(out);
        return out.toString();
    }

    private void collectText(StringBuilder out) {
        for (int i = 0; i < children.nodes.size(); i++) {
            DomNode child = children.nodes.get(i);
            if (child.type == TEXT_NODE || child.type == CDATA_SECTION_NODE) {
                out.append(child.value);
            } else if (child.type == ELEMENT_NODE) {
                child.collectText(out);
            }
        }
    }

    @Override
    public void setTextContent(String textContent) {
        if (type != ELEMENT_NODE) {
            setNodeValue(textContent);
            return;
        }
        for (int i = 0; i < children.nodes.size(); i++) {
            children.nodes.get(i).parent = null;
        }
        children.nodes.clear();
        if (textContent != null && textContent.length() > 0) {
            appendChild(new DomNode(TEXT_NODE, "#text", textContent, owner));
        }
    }

    // ----- Element -----

    @Override
    public String getTagName() {
        return name;
    }

    @Override
    public String getAttribute(String attribute) {
        DomNode found = (DomNode) attributes.getNamedItem(attribute);
        return found == null ? "" : found.value;
    }

    @Override
    public void setAttribute(String attribute, String newValue) {
        DomNode found = (DomNode) attributes.getNamedItem(attribute);
        if (found != null) {
            found.value = newValue;
            return;
        }
        DomNode made = new DomNode(ATTRIBUTE_NODE, attribute, newValue, owner);
        made.parent = this;
        attributes.nodes.add(made);
    }

    @Override
    public void removeAttribute(String attribute) {
        Node found = attributes.getNamedItem(attribute);
        if (found != null) {
            attributes.nodes.remove(found);
        }
    }

    @Override
    public Attr getAttributeNode(String attribute) {
        return (Attr) attributes.getNamedItem(attribute);
    }

    @Override
    public boolean hasAttribute(String attribute) {
        return attributes.getNamedItem(attribute) != null;
    }

    @Override
    public NodeList getElementsByTagName(String tag) {
        Items found = new Items();
        collectElements(tag, found);
        return found;
    }

    private void collectElements(String tag, Items found) {
        for (int i = 0; i < children.nodes.size(); i++) {
            DomNode child = children.nodes.get(i);
            if (child.type == ELEMENT_NODE) {
                if ("*".equals(tag) || child.name.equals(tag)) {
                    found.nodes.add(child);
                }
                child.collectElements(tag, found);
            }
        }
    }

    // ----- 글, 주석 -----

    @Override
    public String getData() {
        return value;
    }

    @Override
    public void setData(String data) {
        value = data;
    }

    @Override
    public int getLength() {
        return value == null ? 0 : value.length();
    }

    // ----- 속성 -----

    @Override
    public String getName() {
        return name;
    }

    @Override
    public String getValue() {
        return value;
    }

    @Override
    public void setValue(String newValue) {
        value = newValue;
    }

    @Override
    public Element getOwnerElement() {
        return type == ATTRIBUTE_NODE ? parent : null;
    }

    // ----- 문서 -----

    @Override
    public Element getDocumentElement() {
        for (int i = 0; i < children.nodes.size(); i++) {
            if (children.nodes.get(i).type == ELEMENT_NODE) {
                return children.nodes.get(i);
            }
        }
        return null;
    }

    private DomNode document() {
        return type == DOCUMENT_NODE ? this : owner;
    }

    @Override
    public Element createElement(String tagName) {
        return new DomNode(ELEMENT_NODE, tagName, null, document());
    }

    @Override
    public Text createTextNode(String data) {
        return new DomNode(TEXT_NODE, "#text", data, document());
    }

    @Override
    public Comment createComment(String data) {
        return new DomNode(COMMENT_NODE, "#comment", data, document());
    }

    @Override
    public Element getElementById(String elementId) {
        return null;
    }

    @Override
    public String toString() {
        return "[" + name + ": " + getNodeValue() + "]";
    }
}
