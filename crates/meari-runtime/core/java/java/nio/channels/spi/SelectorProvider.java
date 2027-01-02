/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.nio.channels.spi;

import java.io.IOException;
import java.nio.channels.Channel;

/**
 * 소켓 채널과 선택기(Selector)를 만들어 주는 곳. 메아리에는 소켓 채널이 없다: 기본 제공자가
 * 없고(null), 물려받은 채널도 없다.
 */
public abstract class SelectorProvider {
    protected SelectorProvider() {
    }

    public static synchronized SelectorProvider provider() {
        return null;
    }

    public Channel inheritedChannel() throws IOException {
        return null;
    }
}
