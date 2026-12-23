package com.antiadobe.app;

import android.os.Bundle;
import android.widget.Toast;
import android.app.Activity;
import android.view.View;
import android.widget.Button;
import android.widget.SeekBar;
import android.widget.TextView;
import android.widget.ToggleButton;

public class AntiAdobeActivity extends Activity {

    private static final String LIB_NAME = "antiadobe_core";

    static {
        System.loadLibrary(LIB_NAME);
    }

    // Native engine handle
    private long nativeEngine;

    // Native method declarations
    private static native long nativeCreate(String dataDir);
    private static native void nativeDestroy(long handle);
    private static native String nativeGetSettings(long handle);
    private static native void nativeUpdateSetting(long handle, String key, String value);
    private static native void nativeResetSettings(long handle);
    private static native String nativeResolveTool(long handle, String input);
    private static native void nativeSetTool(long handle, String tool);
    private static native String nativeGetCurrentTool(long handle);
    private static native boolean nativeSaveCurrent(long handle);
    private static native void nativeExportCurrent(long handle);
    private static native void nativeSetBrushParams(long handle, float size, float opacity);
    private static native void nativeUpdateVectorPath(long handle, String pathData);
    private static native void nativeSetTextContent(long handle, String text);
    private static native long nativeSeekTo(long handle, long positionMs);
    private static native void nativeTogglePlayPause(long handle);
    private static native void nativeSetVolume(long handle, float volume);
    private static native long nativeAddCut(long handle, long startMs, long endMs);
    private static native long nativeExportFrame(long handle, long timestampMs);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        // Initialize native engine with app data directory
        String dataDir = getFilesDir().getAbsolutePath();
        nativeEngine = nativeCreate(dataDir);

        // Handle button clicks
        Button btnSelect = findViewById(R.id.btn_select);
        Button btnBrush = findViewById(R.id.btn_brush);
        Button btnVector = findViewById(R.id.btn_vector);
        Button btnText = findViewById(R.id.btn_text);
        Button btnVideo = findViewById(R.id.btn_video);
        Button btnExport = findViewById(R.id.btn_export);
        Button btnSave = findViewById(R.id.btn_save);
        Button btnExportFile = findViewById(R.id.btn_export_file);

        final SeekBar seekBar = findViewById(R.id.seek_bar);
        final TextView timeLabel = findViewById(R.id.time_label);
        final ToggleButton playPause = findViewById(R.id.play_pause);

        btnSelect.setOnClickListener(v -> onToolSelected("select"));
        btnBrush.setOnClickListener(v -> onToolSelected("brush"));
        btnVector.setOnClickListener(v -> onToolSelected("vector"));
        btnText.setOnClickListener(v -> onToolSelected("text"));
        btnVideo.setOnClickListener(v -> onToolSelected("video"));
        btnExport.setOnClickListener(v -> onToolSelected("export"));
        btnSave.setOnClickListener(v -> nativeSaveCurrent(nativeEngine));
        btnExportFile.setOnClickListener(v -> nativeExportCurrent(nativeEngine));

        seekBar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override
            public void onProgressChanged(SeekBar seekBar, int progress, boolean fromUser) {
                if (fromUser) {
                    nativeSeekTo(nativeEngine, progress);
                    timeLabel.setText(String.format("%.1f%%", progress / 10.0));
                }
            }

            @Override
            public void onStartTrackingTouch(SeekBar seekBar) {}

            @Override
            public void onStopTrackingTouch(SeekBar seekBar) {}
        });

        playPause.setOnCheckedChangeListener((buttonView, isChecked) -> {
            if (isChecked) {
                nativeTogglePlayPause(nativeEngine);
                playPause.setText("Pause");
            } else {
                playPause.setText("Play");
            }
        });

        // Set up status
        Toast.makeText(this, "AntiAdobe Creative Suite v1.1 - Video Editing", Toast.LENGTH_LONG).show();
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        if (nativeEngine != 0) {
            nativeDestroy(nativeEngine);
            nativeEngine = 0;
        }
    }

    private void onToolSelected(String tool) {
        nativeSetTool(nativeEngine, tool);
    }
}