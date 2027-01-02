/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang.reflect;

import java.io.Serializable;
import java.util.HashMap;

/**
 * 동적 대리 객체: 실행 중에 인터페이스들을 구현한 클래스를 만들고, 그 메서드가 불리면 모두
 * InvocationHandler.invoke로 넘긴다. 클래스는 런타임이 만든다 (같은 인터페이스 묶음에는 같은
 * 클래스를 다시 쓴다). 메아리의 클래스 로더는 하나뿐이라 loader는 보지 않는다.
 */
public class Proxy implements Serializable {
    private static final long serialVersionUID = -2222568056686623797L;
    private static final HashMap<String, Class<?>> classes = new HashMap<String, Class<?>>();

    protected InvocationHandler h;

    protected Proxy(InvocationHandler h) {
        this.h = h;
    }

    public static Class<?> getProxyClass(ClassLoader loader, Class<?>... interfaces)
            throws IllegalArgumentException {
        if (interfaces == null) {
            throw new NullPointerException("interfaces == null");
        }
        StringBuilder key = new StringBuilder();
        for (int i = 0; i < interfaces.length; i++) {
            if (interfaces[i] == null) {
                throw new NullPointerException("interfaces[" + i + "] == null");
            }
            key.append(interfaces[i].getName()).append(';');
        }
        synchronized (classes) {
            Class<?> made = classes.get(key.toString());
            if (made == null) {
                made = define("$Proxy" + classes.size(), interfaces);
                classes.put(key.toString(), made);
            }
            return made;
        }
    }

    public static Object newProxyInstance(ClassLoader loader, Class<?>[] interfaces,
            InvocationHandler invocationHandler) throws IllegalArgumentException {
        if (invocationHandler == null) {
            throw new NullPointerException("invocationHandler == null");
        }
        Proxy proxy = (Proxy) allocate(getProxyClass(loader, interfaces));
        proxy.h = invocationHandler;
        return proxy;
    }

    public static boolean isProxyClass(Class<?> cl) {
        if (cl == null) {
            throw new NullPointerException("cl == null");
        }
        return cl != Proxy.class && Proxy.class.isAssignableFrom(cl) && cl.getName().startsWith("$Proxy");
    }

    public static InvocationHandler getInvocationHandler(Object proxy)
            throws IllegalArgumentException {
        if (!(proxy instanceof Proxy)) {
            throw new IllegalArgumentException("not a proxy instance");
        }
        return ((Proxy) proxy).h;
    }

    private static native Class<?> define(String name, Class<?>[] interfaces);

    private static native Object allocate(Class<?> proxyClass);
}
