package dev.meari.alarm;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;

/** 알람이 울리면 불리는 것 (매니페스트에 적어 둔, 클래스로 가리키는 받는 것). */
public class Ring extends BroadcastReceiver {
    static int rings;

    @Override
    public void onReceive(Context context, Intent intent) {
        rings++;
        MainActivity.note("울림" + rings + (MainActivity.ACTION_RING.equals(intent.getAction())
                ? "" : "?"));
    }
}
