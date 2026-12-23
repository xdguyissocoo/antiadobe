package com.antiadobe.app;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.PorterDuff;
import android.os.Bundle;
import android.util.AttributeSet;
import android.view.MotionEvent;
import android.view.View;
import androidx.appcompat.app.AppCompatActivity;
import java.util.ArrayList;
import java.util.List;

public class AntiAdobeActivity extends AppCompatActivity {

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        // Initialize native engine
        String dataDir = getFilesDir().getAbsolutePath();
        CreativeEngine engine = new CreativeEngine(dataDir);

        // Get settings from native
        String settings = engine.getSettings();
        // TODO: Parse and apply settings

        // Handle button clicks
        findViewById(R.id.btn_select).setOnClickListener(v -> onToolSelected("select"));
        findViewById(R.id.btn_brush).setOnClickListener(v -> onToolSelected("brush"));
        findViewById(R.id.btn_vector).setOnClickListener(v -> onToolSelected("vector"));
        findViewById(R.id.btn_text).setOnClickListener(v -> onToolSelected("text"));
        findViewById(R.id.btn_video).setOnClickListener(v -> onToolSelected("video"));
        findViewById(R.id.btn_export).setOnClickListener(v -> onToolSelected("export"));
        findViewById(R.id.btn_save).setOnClickListener(v -> engine.saveCurrent());
        findViewById(R.id.btn_export_file).setOnClickListener(v -> engine.exportCurrent());

        // Set up custom view for drawing
        DrawingView drawingView = findViewById(R.id.drawing_view);
        drawingView.setEngine(engine);
    }

    private void onToolSelected(String tool) {
        // TODO: Send tool selection to native engine
    }

    // Custom drawing view
    public static class DrawingView extends View {
        private Bitmap mBitmap;
        private Canvas mCanvas;
        private Paint mPaint;
        private Path mPath;
        private List<Path> mUndoStack;
        private CreativeEngine mEngine;

        public DrawingView(AntiAdobeActivity activity) {
            super(activity);
            init();
        }

        public DrawingView(android.content.Context context, AttributeSet attrs) {
            super(context, attrs);
            init();
        }

        public DrawingView(android.content.Context context) {
            super(context);
            init();
        }

        private void init() {
            mPaint = new Paint();
            mPaint.setAntiAlias(true);
            mPaint.setDither(true);
            mPaint.setColor(Color.BLACK);
            mPaint.setStyle(Paint.Style.STROKE);
            mPaint.setStrokeWidth(20f);
            mPath = new Path();
            mUndoStack = new ArrayList<>();
        }

        public void setEngine(CreativeEngine engine) {
            mEngine = engine;
        }

        @Override
        protected void onSizeChanged(int w, int h, int oldw, int oldh) {
            super.onSizeChanged(w, h, oldw, oldh);
            mBitmap = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
            mCanvas = new Canvas(mBitmap);
            mCanvas.drawColor(Color.WHITE);
        }

        @Override
        public boolean onTouchEvent(MotionEvent event) {
            float x = event.getX();
            float y = event.getY();

            switch (event.getAction()) {
                case MotionEvent.ACTION_DOWN:
                    mPath.moveTo(x, y);
                    break;
                case MotionEvent.ACTION_MOVE:
                    mPath.lineTo(x, y);
                    break;
                case MotionEvent.ACTION_UP:
                    // Draw to canvas and add to undo stack
                    mCanvas.drawPath(mPath, mPaint);
                    mUndoStack.add((Path) mPath.clone());
                    mPath.reset();
                    invalidate();
                    break;
            }
            return true;
        }

        @Override
        protected void onDraw(Canvas canvas) {
            super.onDraw(canvas);
            canvas.drawBitmap(mBitmap, 0, 0, null);
            canvas.drawPath(mPath, mPaint);
        }
    }
}