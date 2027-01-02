/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media;

import android.content.Context;
import android.content.res.AssetFileDescriptor;
import android.net.Uri;
import android.os.Handler;
import dev.meari.android.Host;
import java.io.FileDescriptor;
import java.io.IOException;

/**
 * 소리 파일 하나를 튼다 (음악, 긴 효과음). 읽는 형식은 WAV와 Ogg뿐이고, 파일을 통째로
 * 풀어서 들고 있는다. 인터넷 주소와 동영상은 없다. 폰의 MediaPlayer처럼 순서가 틀린
 * 호출에 까다롭지는 않다: 준비되지 않은 채 start를 부르면 아무 소리도 나지 않는다.
 */
public class MediaPlayer {
    public static final int MEDIA_ERROR_UNKNOWN = 1;
    public static final int MEDIA_ERROR_UNSUPPORTED = -1010;

    public interface OnCompletionListener {
        void onCompletion(MediaPlayer mp);
    }

    public interface OnPreparedListener {
        void onPrepared(MediaPlayer mp);
    }

    public interface OnErrorListener {
        boolean onError(MediaPlayer mp, int what, int extra);
    }

    public interface OnSeekCompleteListener {
        void onSeekComplete(MediaPlayer mp);
    }

    private final Handler handler = new Handler(android.os.Looper.getMainLooper());
    private byte[] source;
    private int voice;
    private boolean looping;
    private boolean started;
    private float left = 1f;
    private float right = 1f;
    private OnCompletionListener onCompletion;
    private OnPreparedListener onPrepared;
    private OnErrorListener onError;
    private OnSeekCompleteListener onSeekComplete;

    /** 다 틀었는지 가끔 들여다본다. */
    private final Runnable watch = new Runnable() {
        public void run() {
            if (!started || voice == 0) {
                return;
            }
            if (Host.audioPlaying(voice)) {
                handler.postDelayed(this, 50);
                return;
            }
            started = false;
            if (onCompletion != null) {
                onCompletion.onCompletion(MediaPlayer.this);
            }
        }
    };

    public MediaPlayer() {
    }

    /** 앱에 든 소리 파일로, 바로 틀 수 있게 준비된 것. 못 읽으면 null. */
    public static MediaPlayer create(Context context, int resid) {
        String path = Host.resourcePath(resid);
        return ready(path == null ? null : Host.apkFile(path));
    }

    public static MediaPlayer create(Context context, Uri uri) {
        return ready(uri == null ? null : Host.readFile(uri.getPath()));
    }

    private static MediaPlayer ready(byte[] data) {
        if (data == null) {
            return null;
        }
        MediaPlayer player = new MediaPlayer();
        player.source = data;
        try {
            player.prepare();
        } catch (IOException e) {
            return null;
        }
        return player;
    }

    public void setDataSource(String path) throws IOException {
        source = Host.readFile(path);
        if (source == null) {
            throw new IOException("setDataSource failed: " + path);
        }
    }

    public void setDataSource(Context context, Uri uri) throws IOException {
        setDataSource(uri == null ? null : uri.getPath());
    }

    public void setDataSource(FileDescriptor fd) throws IOException {
        source = AssetFileDescriptor.bytesOf(fd);
        if (source == null) {
            Host.notice("MediaPlayer.setDataSource(FileDescriptor) (앱에 든 파일만 됨)");
            throw new IOException("setDataSource failed");
        }
    }

    public void setDataSource(FileDescriptor fd, long offset, long length) throws IOException {
        setDataSource(fd);
    }

    public void setDataSource(AssetFileDescriptor afd) throws IOException {
        source = afd.bytes();
    }

    public void prepare() throws IOException {
        if (source == null) {
            throw new IllegalStateException("prepare() without a data source");
        }
        drop();
        voice = Host.audioDecode(source);
        if (voice == 0) {
            throw new IOException("Prepare failed.: status=0x1");
        }
        Host.audioLoops(voice, looping ? -1 : 0);
        Host.audioVolume(voice, left, right);
    }

    /** 준비는 바로 끝난다. 알림은 폰에서처럼 나중에 메인 스레드에서 온다. */
    public void prepareAsync() {
        boolean ok;
        try {
            prepare();
            ok = true;
        } catch (IOException e) {
            ok = false;
        }
        final boolean prepared = ok;
        handler.post(new Runnable() {
            public void run() {
                if (prepared) {
                    if (onPrepared != null) {
                        onPrepared.onPrepared(MediaPlayer.this);
                    }
                } else if (onError != null) {
                    onError.onError(MediaPlayer.this, MEDIA_ERROR_UNKNOWN, MEDIA_ERROR_UNSUPPORTED);
                }
            }
        });
    }

    private void drop() {
        if (voice != 0) {
            Host.audioRelease(voice);
            voice = 0;
        }
        started = false;
    }

    public void start() {
        if (voice == 0) {
            return;
        }
        started = true;
        Host.audioPlay(voice);
        handler.removeCallbacks(watch);
        handler.postDelayed(watch, 50);
    }

    public void pause() {
        if (voice != 0) {
            started = false;
            Host.audioStop(voice, false);
        }
    }

    public void stop() {
        if (voice != 0) {
            started = false;
            Host.audioStop(voice, true);
        }
    }

    public void reset() {
        drop();
        source = null;
        looping = false;
        left = 1f;
        right = 1f;
    }

    public void release() {
        drop();
        source = null;
        handler.removeCallbacks(watch);
    }

    public boolean isPlaying() {
        return voice != 0 && started && Host.audioPlaying(voice);
    }

    public void setLooping(boolean looping) {
        this.looping = looping;
        if (voice != 0) {
            Host.audioLoops(voice, looping ? -1 : 0);
        }
    }

    public boolean isLooping() {
        return looping;
    }

    public void setVolume(float leftVolume, float rightVolume) {
        left = leftVolume;
        right = rightVolume;
        if (voice != 0) {
            Host.audioVolume(voice, leftVolume, rightVolume);
        }
    }

    /** 길이 (밀리초). 준비되지 않았으면 -1. */
    public int getDuration() {
        if (voice == 0) {
            return -1;
        }
        return (int) (Host.audioInfo(voice, 0) * 1000L / Host.audioInfo(voice, 3));
    }

    public int getCurrentPosition() {
        if (voice == 0) {
            return 0;
        }
        return (int) (Host.audioInfo(voice, 1) * 1000L / Host.audioInfo(voice, 3));
    }

    public void seekTo(int msec) {
        if (voice == 0) {
            return;
        }
        Host.audioSeek(voice, (int) (msec * (long) Host.audioInfo(voice, 3) / 1000));
        if (onSeekComplete != null) {
            handler.post(new Runnable() {
                public void run() {
                    if (onSeekComplete != null) {
                        onSeekComplete.onSeekComplete(MediaPlayer.this);
                    }
                }
            });
        }
    }

    public int getAudioSessionId() {
        return voice;
    }

    public void setAudioStreamType(int streamtype) {
    }

    public void setAudioAttributes(AudioAttributes attributes) {
    }

    public void setWakeMode(Context context, int mode) {
    }

    public void setScreenOnWhilePlaying(boolean screenOn) {
    }

    public void setOnCompletionListener(OnCompletionListener listener) {
        onCompletion = listener;
    }

    public void setOnPreparedListener(OnPreparedListener listener) {
        onPrepared = listener;
    }

    public void setOnErrorListener(OnErrorListener listener) {
        onError = listener;
    }

    public void setOnSeekCompleteListener(OnSeekCompleteListener listener) {
        onSeekComplete = listener;
    }

    /** 이 소리가 끝나면 이어서 틀 것: 메아리는 이어 틀지 않는다. */
    public void setNextMediaPlayer(MediaPlayer next) {
        Host.notice("MediaPlayer.setNextMediaPlayer (이어 틀지 않음)");
    }
}
