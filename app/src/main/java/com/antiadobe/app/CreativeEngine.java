package com.antiadobe.app;

public class CreativeEngine {
    private long nativeHandle;

    public CreativeEngine(String dataDir) {
        nativeHandle = nativeCreate(dataDir);
    }

    public void destroy() {
        if (nativeHandle != 0) {
            nativeDestroy(nativeHandle);
            nativeHandle = 0;
        }
    }

    public String getSettings() {
        return nativeGetSettings(nativeHandle);
    }

    public void updateSetting(String key, String value) {
        nativeUpdateSetting(nativeHandle, key, value);
    }

    public void resetSettings() {
        nativeResetSettings(nativeHandle);
    }

    public String resolveTool(String input) {
        return nativeResolveTool(nativeHandle, input);
    }

    // Native method declarations
    private static native long nativeCreate(String dataDir);
    private static native void nativeDestroy(long handle);
    private static native String nativeGetSettings(long handle);
    private static native void nativeUpdateSetting(long handle, String key, String value);
    private static native void nativeResetSettings(long handle);
    private static native String nativeResolveTool(long handle, String input);
}