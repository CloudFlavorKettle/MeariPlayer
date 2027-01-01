package dev.meari.pages;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;

/** 열리자마자 결과를 돌려주고 닫히는 화면. */
public class PickActivity extends Activity {
    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        setResult(RESULT_OK, new Intent().putExtra("what", "사과"));
        finish();
    }
}
