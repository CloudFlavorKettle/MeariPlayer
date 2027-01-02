/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import java.util.concurrent.Executor;

/** 맡긴 일을 메인 스레드의 다음 차례에 돌리는 실행기 (Context.getMainExecutor). */
public final class MainExecutor implements Executor {
    private static final MainExecutor INSTANCE = new MainExecutor();

    private MainExecutor() {
    }

    public static Executor get() {
        return INSTANCE;
    }

    public void execute(Runnable command) {
        if (command == null) {
            throw new NullPointerException("command == null");
        }
        Host.postToMain(command, 0);
    }
}
