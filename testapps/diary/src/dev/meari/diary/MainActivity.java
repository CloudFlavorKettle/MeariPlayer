package dev.meari.diary;

import android.app.Activity;
import android.os.Bundle;
import android.text.Html;
import android.text.TextUtils;
import android.view.View;
import android.widget.AdapterView;
import android.widget.GridView;
import android.widget.SimpleAdapter;
import android.widget.TextView;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.text.DecimalFormat;
import java.text.DecimalFormatSymbols;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Calendar;
import java.util.Date;
import java.util.EnumMap;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * 날짜·JSON·격자 목록 테스트 앱. 일지의 항목들을 JSON으로 읽어 격자에 늘어놓는다. 칸을 누르면
 * 그 항목의 "끝남"이 뒤집히고, 바뀐 일지는 JSON 파일로 저장되어 다시 켜도 남는다.
 */
public class MainActivity extends Activity {
    enum Mood { GOOD, SOSO, BAD }

    /** 처음 켰을 때의 일지. 시각은 1970년부터의 밀리초 (UTC). */
    static final String FIRST = "{\"판\": 1, \"항목\": ["
            + "{\"title\": \"산책\", \"when\": 1577923200000, \"cost\": 0, \"done\": true},"
            + "{\"title\": \"장보기\", \"when\": 1578042000000, \"cost\": 23450.5, \"done\": false},"
            + "{\"title\": \"책 \\\"메아리\\\"\", \"when\": 1580515199000, \"cost\": 12000, \"done\": false},"
            + "{\"title\": \"윤날\", \"when\": 1582934400000, \"cost\": 1234567.891, \"done\": true},"
            + "{\"title\": \"모임\", \"when\": 1609459199000, \"cost\": 0.5, \"done\": false}"
            + "]}";

    private final List<Map<String, Object>> rows = new ArrayList<Map<String, Object>>();
    private JSONObject diary;
    private TextView status;
    private GridView grid;
    private SimpleAdapter adapter;

    private final SimpleDateFormat shortDay = new SimpleDateFormat("M/d (E)", Locale.KOREA);
    private final SimpleDateFormat full = new SimpleDateFormat("yyyy-MM-dd HH:mm:ss Z", Locale.US);
    private final DecimalFormat money =
            new DecimalFormat("#,##0.00원", new DecimalFormatSymbols(Locale.US));

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.main);
        status = (TextView) findViewById(R.id.status);
        grid = (GridView) findViewById(R.id.grid);

        Date now = new Date();
        String today = new SimpleDateFormat("yyyy년 M월 d일 EEEE a h:mm", Locale.KOREA).format(now);
        ((TextView) findViewById(R.id.today)).setText(today);

        boolean saved = load();
        adapter = new SimpleAdapter(this, rows, R.layout.cell,
                new String[] {"title", "when", "cost", "done"},
                new int[] {R.id.cell_title, R.id.cell_when, R.id.cell_cost, R.id.cell_done});
        adapter.setViewBinder(new SimpleAdapter.ViewBinder() {
            public boolean setViewValue(View view, Object data, String text) {
                if (view.getId() == R.id.cell_done) {
                    ((TextView) view).setText(Boolean.TRUE.equals(data) ? "끝남" : "");
                    return true;
                }
                return false;
            }
        });
        grid.setAdapter(adapter);
        grid.setOnItemClickListener(new AdapterView.OnItemClickListener() {
            public void onItemClick(AdapterView<?> parent, View view, int position, long id) {
                toggle(position);
            }
        });
        findViewById(R.id.add).setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                add();
            }
        });
        findViewById(R.id.sum).setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                sum();
            }
        });
        findViewById(R.id.misc).setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                misc();
            }
        });
        status.setText((saved ? "저장된 일지 " : "새 일지 ") + rows.size() + "개, 판 "
                + diary.optInt("판") + ", " + grid.getNumColumns() + "칸");
    }

    private File file() {
        return new File(getFilesDir(), "diary.json");
    }

    /** 저장된 일지를 읽는다. 없거나 깨졌으면 처음 것으로 시작한다. 저장된 것이었으면 true. */
    private boolean load() {
        boolean saved = false;
        try {
            File file = file();
            if (file.exists()) {
                byte[] bytes = new byte[(int) file.length()];
                FileInputStream in = new FileInputStream(file);
                int got = in.read(bytes);
                in.close();
                diary = new JSONObject(new String(bytes, 0, Math.max(got, 0), "UTF-8"));
                diary.getJSONArray("항목");
                saved = true;
            }
        } catch (Exception e) {
            diary = null;
        }
        try {
            if (diary == null) {
                diary = new JSONObject(FIRST);
            }
            fill();
        } catch (JSONException e) {
            throw new RuntimeException(e);
        }
        return saved;
    }

    /** 일지의 항목들을 격자가 보여 줄 값 묶음들로 옮긴다. */
    private void fill() throws JSONException {
        rows.clear();
        JSONArray items = diary.getJSONArray("항목");
        for (int i = 0; i < items.length(); i++) {
            JSONObject item = items.getJSONObject(i);
            Map<String, Object> row = new HashMap<String, Object>();
            row.put("title", item.getString("title"));
            row.put("when", shortDay.format(new Date(item.getLong("when"))));
            row.put("cost", money.format(item.getDouble("cost")));
            row.put("done", Boolean.valueOf(item.optBoolean("done")));
            rows.add(row);
        }
    }

    private void save() {
        try {
            diary.put("판", diary.optInt("판") + 1);
            FileOutputStream out = new FileOutputStream(file());
            out.write(diary.toString(2).getBytes("UTF-8"));
            out.close();
            fill();
            adapter.notifyDataSetChanged();
        } catch (Exception e) {
            status.setText("저장 실패: " + e);
        }
    }

    /** 칸을 눌렀다: 끝남을 뒤집고, 그 날짜에 대해 셈한 것을 보여 준다. */
    private void toggle(int position) {
        try {
            JSONObject item = diary.getJSONArray("항목").getJSONObject(position);
            boolean done = !item.optBoolean("done");
            item.put("done", done);
            Date when = new Date(item.getLong("when"));
            Calendar calendar = Calendar.getInstance();
            calendar.setTime(when);
            calendar.add(Calendar.DAY_OF_MONTH, 7);
            String week = new SimpleDateFormat("M월 d일", Locale.KOREA).format(calendar.getTime());
            long days = (when.getTime() - System.currentTimeMillis()) / 86400000L;
            save();
            status.setText(item.getString("title") + (done ? ": 끝남" : ": 아직") + "\n"
                    + full.format(when) + "\n이레 뒤 " + week + ", " + days + "일 남음, "
                    + calendar.get(Calendar.DAY_OF_YEAR) + "번째 날");
        } catch (JSONException e) {
            status.setText("오류: " + e.getMessage());
        }
    }

    /** 지금 시각으로 새 항목을 더한다. */
    private void add() {
        try {
            JSONArray items = diary.getJSONArray("항목");
            JSONObject item = new JSONObject();
            item.put("title", "기록 " + (items.length() + 1));
            item.put("when", System.currentTimeMillis());
            item.put("cost", items.length() * 1000);
            item.put("done", false);
            items.put(item);
            save();
            status.setText("더했습니다: " + items.length() + "개");
        } catch (JSONException e) {
            status.setText("오류: " + e.getMessage());
        }
    }

    /** 돈을 모두 더하고, 글로 적힌 날짜를 읽어 본다. */
    private void sum() {
        try {
            JSONArray items = diary.getJSONArray("항목");
            double total = 0;
            int done = 0;
            for (int i = 0; i < items.length(); i++) {
                total += items.getJSONObject(i).getDouble("cost");
                if (items.getJSONObject(i).optBoolean("done")) {
                    done++;
                }
            }
            Date parsed = new SimpleDateFormat("yyyy-MM-dd HH:mm", Locale.US)
                    .parse("2020-03-01 09:30");
            Calendar calendar = Calendar.getInstance();
            calendar.setTime(parsed);
            status.setText("모두 " + money.format(total) + ", 끝난 것 " + done + "/"
                    + items.length() + "\n읽은 날짜 " + parsed.getTime() + " "
                    + calendar.get(Calendar.DAY_OF_WEEK) + "요일째\n"
                    + new DecimalFormat("0.0%").format(done / (double) items.length()));
        } catch (Exception e) {
            status.setText("오류: " + e);
        }
    }

    /** 이름으로 찾기와 HTML 풀기 등 자잘한 것들. */
    private void misc() {
        StringBuilder out = new StringBuilder();
        EnumMap<Mood, String> moods = new EnumMap<Mood, String>(Mood.class);
        moods.put(Mood.BAD, "흐림");
        moods.put(Mood.GOOD, "맑음");
        out.append(moods.size()).append(moods.keySet()).append(moods.get(Mood.GOOD));
        out.append(' ').append(Enum.valueOf(Mood.class, "SOSO").ordinal());
        try {
            Enum.valueOf(Mood.class, "없음");
        } catch (IllegalArgumentException e) {
            out.append(" 없는값");
        }
        try {
            out.append(' ').append(Class.forName("dev.meari.diary.MainActivity$Mood").getSimpleName());
            Class.forName("dev.meari.diary.Nothing");
        } catch (ClassNotFoundException e) {
            out.append(" 없는클래스");
        }
        out.append('\n').append(Html.fromHtml("<p>굵은 <b>글</b> &amp; 둘째</p><p>문단</p>"));
        out.append(' ').append(TextUtils.htmlEncode("<a & \"b\">"));
        // 매니페스트에 적어 둔 값과, 이 화면을 연 Intent.
        try {
            Bundle meta = getPackageManager().getActivityInfo(getComponentName(),
                    android.content.pm.PackageManager.GET_META_DATA).metaData;
            out.append(' ').append(meta.getInt("칸")).append(meta.getString("이름"));
            out.append(' ').append(getComponentName().getShortClassName());
        } catch (android.content.pm.PackageManager.NameNotFoundException e) {
            out.append(" 없는화면");
        }
        out.append(' ').append(getIntent().getAction());
        status.setText(out.toString());
    }
}
