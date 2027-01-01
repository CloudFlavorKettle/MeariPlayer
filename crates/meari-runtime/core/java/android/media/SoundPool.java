/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media;

import android.content.Context;
import android.content.res.AssetFileDescriptor;
import android.os.Handler;
import dev.meari.android.Host;
import java.util.ArrayList;

/**
 * 짧은 효과음 여럿을 미리 풀어 두고 겹쳐 튼다. 소리 파일은 WAV와 Ogg만 읽는다.
 * 폰과 달리 load가 끝났을 때 이미 다 풀려 있다 (알림은 그 뒤에 메인 스레드에서 온다).
 */
public class SoundPool {
    public interface OnLoadCompleteListener {
        void onLoadComplete(SoundPool soundPool, int sampleId, int status);
    }

    private final int maxStreams;
    /** 소리 번호(1부터) → 풀어 둔 소리의 목소리 번호. 못 푼 것과 지운 것은 0. */
    private final ArrayList<Integer> sounds = new ArrayList<Integer>();
    /** 틀고 있는 것들: {내준 번호, 목소리 번호, 멈춰 둠(1)}. 오래된 것이 앞. */
    private final ArrayList<int[]> streams = new ArrayList<int[]>();
    private int nextStream = 1;
    private OnLoadCompleteListener listener;
    private boolean released;

    public SoundPool(int maxStreams, int streamType, int srcQuality) {
        if (maxStreams <= 0) {
            throw new IllegalArgumentException("maxStreams must be > 0");
        }
        this.maxStreams = maxStreams;
    }

    public void setOnLoadCompleteListener(OnLoadCompleteListener listener) {
        this.listener = listener;
    }

    private int add(byte[] data) {
        int voice = data == null || released ? 0 : Host.audioDecode(data);
        sounds.add(voice);
        final int id = sounds.size();
        final int status = voice == 0 ? -1 : 0;
        final OnLoadCompleteListener target = listener;
        if (target != null) {
            new Handler().post(new Runnable() {
                public void run() {
                    target.onLoadComplete(SoundPool.this, id, status);
                }
            });
        }
        return id;
    }

    public int load(Context context, int resId, int priority) {
        String path = Host.resourcePath(resId);
        return add(path == null ? null : Host.apkFile(path));
    }

    public int load(String path, int priority) {
        return add(Host.readFile(path));
    }

    public int load(AssetFileDescriptor afd, int priority) {
        return add(afd == null ? null : afd.bytes());
    }

    public boolean unload(int soundID) {
        if (soundID < 1 || soundID > sounds.size() || sounds.get(soundID - 1) == 0) {
            return false;
        }
        Host.audioRelease(sounds.get(soundID - 1));
        sounds.set(soundID - 1, 0);
        return true;
    }

    /** 다 울린 것들의 자리를 비운다. */
    private void prune() {
        for (int i = streams.size() - 1; i >= 0; i--) {
            int[] stream = streams.get(i);
            if (stream[2] == 0 && !Host.audioPlaying(stream[1])) {
                Host.audioRelease(stream[1]);
                streams.remove(i);
            }
        }
    }

    private int[] find(int streamID) {
        for (int i = 0; i < streams.size(); i++) {
            if (streams.get(i)[0] == streamID) {
                return streams.get(i);
            }
        }
        return null;
    }

    /** 소리를 튼다. 내준 번호(0이면 실패)로 나중에 멈추거나 크기를 바꾼다. */
    public final int play(int soundID, float leftVolume, float rightVolume, int priority,
            int loop, float rate) {
        if (released || soundID < 1 || soundID > sounds.size() || sounds.get(soundID - 1) == 0) {
            return 0;
        }
        prune();
        // 한꺼번에 틀 수 있는 수를 넘으면 가장 오래된 것을 끊는다.
        while (streams.size() >= maxStreams) {
            Host.audioRelease(streams.remove(0)[1]);
        }
        int voice = Host.audioShare(sounds.get(soundID - 1));
        if (voice == 0) {
            return 0;
        }
        Host.audioVolume(voice, leftVolume, rightVolume);
        Host.audioLoops(voice, loop);
        Host.audioSpeed(voice, rate);
        Host.audioPlay(voice);
        int id = nextStream++;
        streams.add(new int[] {id, voice, 0});
        return id;
    }

    public final void pause(int streamID) {
        int[] stream = find(streamID);
        if (stream != null && Host.audioPlaying(stream[1])) {
            stream[2] = 1;
            Host.audioStop(stream[1], false);
        }
    }

    public final void resume(int streamID) {
        int[] stream = find(streamID);
        if (stream != null && stream[2] == 1) {
            stream[2] = 0;
            Host.audioPlay(stream[1]);
        }
    }

    public final void autoPause() {
        for (int i = 0; i < streams.size(); i++) {
            pause(streams.get(i)[0]);
        }
    }

    public final void autoResume() {
        for (int i = 0; i < streams.size(); i++) {
            resume(streams.get(i)[0]);
        }
    }

    public final void stop(int streamID) {
        int[] stream = find(streamID);
        if (stream != null) {
            Host.audioRelease(stream[1]);
            streams.remove(stream);
        }
    }

    public final void setVolume(int streamID, float leftVolume, float rightVolume) {
        int[] stream = find(streamID);
        if (stream != null) {
            Host.audioVolume(stream[1], leftVolume, rightVolume);
        }
    }

    public final void setLoop(int streamID, int loop) {
        int[] stream = find(streamID);
        if (stream != null) {
            Host.audioLoops(stream[1], loop);
        }
    }

    public final void setRate(int streamID, float rate) {
        int[] stream = find(streamID);
        if (stream != null) {
            Host.audioSpeed(stream[1], rate);
        }
    }

    public final void setPriority(int streamID, int priority) {
    }

    public final void release() {
        released = true;
        for (int i = 0; i < streams.size(); i++) {
            Host.audioRelease(streams.get(i)[1]);
        }
        streams.clear();
        for (int i = 0; i < sounds.size(); i++) {
            if (sounds.get(i) != 0) {
                Host.audioRelease(sounds.get(i));
                sounds.set(i, 0);
            }
        }
    }

    public static class Builder {
        private int maxStreams = 1;

        public Builder setMaxStreams(int maxStreams) {
            this.maxStreams = maxStreams;
            return this;
        }

        public Builder setAudioAttributes(AudioAttributes attributes) {
            return this;
        }

        public SoundPool build() {
            return new SoundPool(maxStreams, AudioManager.STREAM_MUSIC, 0);
        }
    }
}
