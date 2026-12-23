package com.antiadobe.app;

import android.os.Bundle;
import android.widget.Toast;
import androidx.appcompat.app.AppCompatActivity;

public class MainActivity extends AppCompatActivity {
    static {
        System.loadLibrary("antiadobe_core");
    }

    private CreativeEngine nativeEngine;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        // Initialize native engine with app data directory
        String dataDir = getFilesDir().getAbsolutePath();
        nativeEngine = new CreativeEngine(dataDir);

        // Initialize settings from native
        String settingsJson = nativeEngine.getSettings();
        // TODO: Apply settings to UI

        Toast.makeText(this, "AntiAdobe Creative Suite v" + nativeEngine.getVersion(), Toast.LENGTH_LONG).show();
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        if (nativeEngine != null) {
            nativeEngine.destroy();
            nativeEngine = null;
        }
    }

    // Tool selection methods
    public void onSelectTool(String tool) {
        nativeEngine.setTool(tool);
        invalidateOptionsMenu();
    }

    public String getCurrentTool() {
        return nativeEngine.getCurrentTool();
    }

    // Action methods
    public void onSave() {
        boolean success = nativeEngine.saveCurrent();
        if (success) {
            Toast.makeText(this, "Saved successfully", Toast.LENGTH_SHORT).show();
        } else {
            Toast.makeText(this, "Save failed", Toast.LENGTH_SHORT).show();
        }
    }

    public void onExport() {
        nativeEngine.exportCurrent();
        Toast.makeText(this, "Export started", Toast.LENGTH_SHORT).show();
    }

    // Tool-specific callbacks
    public void onBrushChanged(float size, float opacity) {
        nativeEngine.setBrushParams(size, opacity);
    }

    public void onVectorPathUpdated(String pathData) {
        nativeEngine.updateVectorPath(pathData);
    }

    public void onTextContentChanged(String text) {
        nativeEngine.setTextContent(text);
    }
}