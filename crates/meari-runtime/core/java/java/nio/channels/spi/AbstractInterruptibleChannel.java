/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.nio.channels.spi;

import java.io.IOException;
import java.nio.channels.Channel;

/** 닫을 수 있는 길의 바탕. 메아리에서는 기다리는 도중에 끊는 일은 없다. */
public abstract class AbstractInterruptibleChannel implements Channel {
    private boolean closed;

    protected AbstractInterruptibleChannel() {
    }

    @Override
    public final boolean isOpen() {
        return !closed;
    }

    @Override
    public final void close() throws IOException {
        if (!closed) {
            closed = true;
            implCloseChannel();
        }
    }

    protected abstract void implCloseChannel() throws IOException;

    protected final void begin() {
    }

    protected final void end(boolean completed) {
    }
}
