/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang;

import java.io.InputStream;
import java.net.URL;

/**
 * 클래스를 이름으로 찾아 주는 것. 메아리에는 하나뿐이다: 자바 기본 부품, 안드로이드 부품, 앱의
 * 클래스를 모두 런타임이 한곳에서 찾는다. 앱이 새 클래스를 만들어 넣는 것(defineClass)과
 * 다른 파일에서 클래스를 읽어 오는 것(DexClassLoader 등)은 없다.
 */
public abstract class ClassLoader {
    private static final ClassLoader SYSTEM = new ClassLoader() {
    };

    private final ClassLoader parent;

    protected ClassLoader() {
        this.parent = null;
    }

    protected ClassLoader(ClassLoader parent) {
        this.parent = parent;
    }

    public static ClassLoader getSystemClassLoader() {
        return SYSTEM;
    }

    public final ClassLoader getParent() {
        return parent;
    }

    public Class<?> loadClass(String name) throws ClassNotFoundException {
        return loadClass(name, false);
    }

    protected Class<?> loadClass(String name, boolean resolve) throws ClassNotFoundException {
        return Class.forName(name);
    }

    protected Class<?> findClass(String name) throws ClassNotFoundException {
        throw new ClassNotFoundException(name);
    }

    protected final Class<?> findLoadedClass(String name) {
        try {
            return Class.forName(name);
        } catch (ClassNotFoundException e) {
            return null;
        }
    }

    protected final Class<?> defineClass(String name, byte[] bytes, int offset, int length) {
        throw new UnsupportedOperationException("메아리는 앱이 만든 클래스를 받아들이지 못합니다: " + name);
    }

    protected final void resolveClass(Class<?> type) {
    }

    /** 앱 파일(APK) 안의 그 경로에 든 파일의 내용. 없으면 null. */
    private static native byte[] resourceBytes(String path);

    /** 클래스 곁에 둔 파일(자바 리소스)의 주소는 내주지 못한다: 내용만 읽을 수 있다. */
    public URL getResource(String name) {
        return null;
    }

    /** 클래스 곁에 둔 파일(자바 리소스): 앱 파일(APK) 안에서 그 경로의 파일을 읽는다. */
    public InputStream getResourceAsStream(String name) {
        if (name == null) {
            throw new NullPointerException();
        }
        while (name.startsWith("/")) {
            name = name.substring(1);
        }
        byte[] bytes = resourceBytes(name);
        return bytes == null ? null : new java.io.ByteArrayInputStream(bytes);
    }

    public static InputStream getSystemResourceAsStream(String name) {
        return getSystemClassLoader().getResourceAsStream(name);
    }

    /** `Class.getResourceAsStream`: "/"로 시작하지 않으면 그 클래스의 꾸러미 폴더에서 찾는다. */
    public static InputStream classResource(Class<?> type, String name) {
        if (name == null) {
            throw new NullPointerException();
        }
        if (!name.startsWith("/")) {
            String className = type.getName();
            int dot = className.lastIndexOf('.');
            if (dot >= 0) {
                name = className.substring(0, dot).replace('.', '/') + "/" + name;
            }
        }
        return getSystemClassLoader().getResourceAsStream(name);
    }

    public static URL getSystemResource(String name) {
        return null;
    }

    public java.util.Enumeration<URL> getResources(String name) throws java.io.IOException {
        return java.util.Collections.enumeration(new java.util.ArrayList<URL>());
    }

    protected URL findResource(String name) {
        return null;
    }

    protected java.util.Enumeration<URL> findResources(String name) throws java.io.IOException {
        return java.util.Collections.enumeration(new java.util.ArrayList<URL>());
    }

    /** 기계어 부품(.so)은 없다. */
    protected String findLibrary(String name) {
        return null;
    }

    protected Package getPackage(String name) {
        return null;
    }

    protected Package[] getPackages() {
        return new Package[0];
    }

    protected Package definePackage(String name, String specTitle, String specVersion,
            String specVendor, String implTitle, String implVersion, String implVendor,
            URL sealBase) throws IllegalArgumentException {
        return null;
    }

    protected final Class<?> defineClass(String name, byte[] bytes, int offset, int length,
            java.security.ProtectionDomain domain) {
        return defineClass(name, bytes, offset, length);
    }

    protected final Class<?> findSystemClass(String name) throws ClassNotFoundException {
        return Class.forName(name);
    }

    public void setDefaultAssertionStatus(boolean enabled) {
    }

    public void setClassAssertionStatus(String name, boolean enabled) {
    }

    public void setPackageAssertionStatus(String name, boolean enabled) {
    }

    public void clearAssertionStatus() {
    }
}
