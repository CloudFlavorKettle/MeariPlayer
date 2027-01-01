package dev.meari.sound;

import android.app.Activity;
import android.content.Context;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioTrack;
import android.media.MediaPlayer;
import android.media.Ringtone;
import android.media.RingtoneManager;
import android.media.SoundPool;
import android.media.ToneGenerator;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * 소리 테스트 앱: 신호음, 효과음(SoundPool), 소리 파일(MediaPlayer), 앱이 만든 소리를
 * 스레드가 흘려보내기(AudioTrack), 벨소리, 소리 크기.
 */
public class SoundActivity extends Activity {
    private TextView status;
    private SoundPool pool;
    private int ding;
    private MediaPlayer player;
    private ToneGenerator tones;
    private Ringtone bell;
    private AudioManager audio;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        status = new TextView(this);
        status.setText("준비 중");
        root.addView(status);

        audio = (AudioManager) getSystemService(Context.AUDIO_SERVICE);
        tones = new ToneGenerator(AudioManager.STREAM_MUSIC, 80);
        bell = RingtoneManager.getRingtone(this,
                RingtoneManager.getDefaultUri(RingtoneManager.TYPE_NOTIFICATION));

        pool = new SoundPool(4, AudioManager.STREAM_MUSIC, 0);
        pool.setOnLoadCompleteListener(new SoundPool.OnLoadCompleteListener() {
            public void onLoadComplete(SoundPool soundPool, int sampleId, int loadStatus) {
                status.setText(loadStatus == 0 ? "효과음 준비됨" : "효과음을 읽지 못함");
            }
        });
        ding = pool.load(this, R.raw.ding, 1);

        add(root, "삑", new View.OnClickListener() {
            public void onClick(View v) {
                tones.startTone(ToneGenerator.TONE_PROP_BEEP2);
                status.setText("삑");
            }
        });
        add(root, "효과음", new View.OnClickListener() {
            public void onClick(View v) {
                int stream = pool.play(ding, 1f, 1f, 1, 0, 1f);
                status.setText(stream != 0 ? "효과음 " + stream : "효과음 실패");
            }
        });
        add(root, "가락", new View.OnClickListener() {
            public void onClick(View v) {
                if (player != null) {
                    player.release();
                }
                player = MediaPlayer.create(SoundActivity.this, R.raw.tune);
                if (player == null) {
                    status.setText("가락을 읽지 못함");
                    return;
                }
                final int length = player.getDuration();
                player.setOnCompletionListener(new MediaPlayer.OnCompletionListener() {
                    public void onCompletion(MediaPlayer mp) {
                        status.setText("가락 끝");
                    }
                });
                player.start();
                status.setText("가락 " + (length / 100) / 10.0 + "초");
            }
        });
        add(root, "흐름", new View.OnClickListener() {
            public void onClick(View v) {
                status.setText("흐름 시작");
                new Thread(new Runnable() {
                    public void run() {
                        final int written = stream();
                        runOnUiThread(new Runnable() {
                            public void run() {
                                status.setText("흐름 끝 " + written);
                            }
                        });
                    }
                }).start();
            }
        });
        add(root, "종", new View.OnClickListener() {
            public void onClick(View v) {
                bell.play();
                status.setText(bell.isPlaying() ? "종 울림" : "종 안 울림");
            }
        });
        add(root, "작게", new View.OnClickListener() {
            public void onClick(View v) {
                audio.adjustStreamVolume(AudioManager.STREAM_MUSIC, AudioManager.ADJUST_LOWER, 0);
                showVolume();
            }
        });
        add(root, "크게", new View.OnClickListener() {
            public void onClick(View v) {
                audio.adjustStreamVolume(AudioManager.STREAM_MUSIC, AudioManager.ADJUST_RAISE, 0);
                showVolume();
            }
        });
        setContentView(root);
    }

    private void showVolume() {
        status.setText("크기 " + audio.getStreamVolume(AudioManager.STREAM_MUSIC) + "/"
                + audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC));
    }

    private void add(LinearLayout root, String label, View.OnClickListener listener) {
        Button button = new Button(this);
        button.setText(label);
        button.setOnClickListener(listener);
        root.addView(button);
    }

    /** 1초짜리 소리(높이가 올라가는 음)를 조금씩 만들어 흘려보낸다. 보낸 점의 수를 돌려준다. */
    private int stream() {
        int rate = 16000;
        int size = AudioTrack.getMinBufferSize(rate, AudioFormat.CHANNEL_OUT_MONO,
                AudioFormat.ENCODING_PCM_16BIT);
        AudioTrack track = new AudioTrack(AudioManager.STREAM_MUSIC, rate,
                AudioFormat.CHANNEL_OUT_MONO, AudioFormat.ENCODING_PCM_16BIT, size,
                AudioTrack.MODE_STREAM);
        track.play();
        short[] chunk = new short[800];
        int total = 0;
        double phase = 0;
        for (int part = 0; part < 20; part++) {
            double step = 2 * Math.PI * (300 + part * 30) / rate;
            for (int i = 0; i < chunk.length; i++) {
                chunk[i] = (short) (Math.sin(phase) * 9000);
                phase += step;
            }
            total += track.write(chunk, 0, chunk.length);
        }
        // 다 나갈 때까지 기다렸다가 놓아준다.
        while (track.getPlaybackHeadPosition() < total) {
            try {
                Thread.sleep(10);
            } catch (InterruptedException e) {
                break;
            }
        }
        track.stop();
        track.release();
        return total;
    }

    @Override
    protected void onDestroy() {
        pool.release();
        tones.release();
        if (player != null) {
            player.release();
        }
        super.onDestroy();
    }
}
