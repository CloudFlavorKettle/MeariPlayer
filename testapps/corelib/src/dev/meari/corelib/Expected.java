package dev.meari.corelib;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.Map;
import java.util.TreeMap;

/**
 * Cases의 검사들을 진짜 자바에서 돌려 `이름<탭>결과`를 한 줄씩 출력한다.
 * build.sh만 쓰고, DEX에는 넣지 않는다.
 */
public class Expected {
    public static void main(String[] args) throws Exception {
        Map<String, String> results = new TreeMap<String, String>();
        for (Method method : Cases.class.getDeclaredMethods()) {
            boolean isCase = Modifier.isPublic(method.getModifiers())
                    && Modifier.isStatic(method.getModifiers())
                    && method.getParameterTypes().length == 0
                    && method.getReturnType() == String.class;
            if (isCase) results.put(method.getName(), (String) method.invoke(null));
        }
        StringBuilder out = new StringBuilder();
        for (Map.Entry<String, String> entry : results.entrySet()) {
            out.append(entry.getKey()).append('\t').append(entry.getValue()).append('\n');
        }
        System.out.write(out.toString().getBytes("UTF-8"));
        System.out.flush();
    }
}
