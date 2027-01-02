/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.logging;

public abstract class Formatter {
    protected Formatter() {
    }

    public abstract String format(LogRecord record);

    /** 메시지의 {0}, {1} 자리에 인자를 넣는다. */
    public String formatMessage(LogRecord record) {
        String message = record.getMessage();
        Object[] params = record.getParameters();
        if (message == null || params == null || params.length == 0) {
            return message;
        }
        StringBuilder out = new StringBuilder();
        int i = 0;
        while (i < message.length()) {
            char c = message.charAt(i);
            int close = c == '{' ? message.indexOf('}', i) : -1;
            if (close > i + 1) {
                try {
                    int index = Integer.parseInt(message.substring(i + 1, close));
                    if (index >= 0 && index < params.length) {
                        out.append(params[index]);
                        i = close + 1;
                        continue;
                    }
                } catch (NumberFormatException e) {
                    // 숫자가 아니면 그대로 둔다.
                }
            }
            out.append(c);
            i++;
        }
        return out.toString();
    }

    public String getHead(Handler h) {
        return "";
    }

    public String getTail(Handler h) {
        return "";
    }
}
