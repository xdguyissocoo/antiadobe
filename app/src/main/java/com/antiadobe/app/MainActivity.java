package com.antiadobe.app;

import android.os.Bundle;
import android.widget.Toast;
import android.app.Activity;

public class MainActivity extends Activity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);
        Toast.makeText(this, "AntiAdobe - use AntiAdobeActivity for main interface", Toast.LENGTH_SHORT).show();
    }
}