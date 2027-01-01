/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.res;

import java.io.ByteArrayInputStream;
import java.io.FileDescriptor;
import java.io.IOException;

/**
 * 앱에 함께 든 파일 하나. 폰에서는 APK 파일 안의 한 구간을 가리키지만, 메아리에서는 그
 * 파일의 내용을 통째로 들고 있다. getFileDescriptor()가 돌려주는 것은 열린 파일이 아니라
 * 이 내용을 다시 찾기 위한 표다 (MediaPlayer와 SoundPool이 알아본다).
 */
public class AssetFileDescriptor implements java.io.Closeable {
    public static final long UNKNOWN_LENGTH = -1;

    /** 최근에 내준 표와 그 내용. 표만 받은 쪽이 내용을 찾을 때 쓴다. */
    private static final FileDescriptor[] TICKETS = new FileDescriptor[16];
    private static final byte[][] CONTENTS = new byte[16][];
    private static int next;

    private final byte[] data;
    private final FileDescriptor ticket = new FileDescriptor();

    /** 메아리 안에서만 쓴다. */
    public AssetFileDescriptor(byte[] data) {
        this.data = data;
        synchronized (TICKETS) {
            TICKETS[next] = ticket;
            CONTENTS[next] = data;
            next = (next + 1) % TICKETS.length;
        }
    }

    /** 메아리 안에서만 쓴다: 이 파일의 내용. */
    public byte[] bytes() {
        return data;
    }

    /** 메아리 안에서만 쓴다: getFileDescriptor()가 내준 표가 가리키는 내용. 모르면 null. */
    public static byte[] bytesOf(FileDescriptor ticket) {
        synchronized (TICKETS) {
            for (int i = 0; i < TICKETS.length; i++) {
                if (TICKETS[i] == ticket) {
                    return CONTENTS[i];
                }
            }
        }
        return null;
    }

    public FileDescriptor getFileDescriptor() {
        return ticket;
    }

    public long getStartOffset() {
        return 0;
    }

    public long getLength() {
        return data.length;
    }

    public long getDeclaredLength() {
        return data.length;
    }

    public java.io.InputStream createInputStream() throws IOException {
        return new ByteArrayInputStream(data);
    }

    public void close() throws IOException {
    }
}
