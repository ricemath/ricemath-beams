      *> Working storage for the superposition, moving load and continuous beam
      *> functions. Fill the tables, set the pointers, then perform a paragraph
      *> of rm-functions-calls.cpy. Tables hold at most 16 items (the C limit).
       01 rm-fn-loads.
          05 rm-fn-load occurs 16.
             10 fn-load-kind usage binary-long unsigned.
             10 filler pic x(4).
             10 fn-load-arg usage comp-2 occurs 4.
       01 rm-fn-loads-f32.
          05 rm-fn-load-f32 occurs 16.
             10 fn4-load-kind usage binary-long unsigned.
             10 fn4-load-arg usage comp-1 occurs 4.
       01 rm-fn-spans.
          05 rm-fn-span occurs 16.
             10 fn-span-length usage comp-2.
             10 fn-span-w usage comp-2.
             10 fn-span-p usage comp-2.
             10 fn-span-a usage comp-2.
       01 rm-fn-spans-f32.
          05 rm-fn-span-f32 occurs 16.
             10 fn4-span-length usage comp-1.
             10 fn4-span-w usage comp-1.
             10 fn4-span-p usage comp-1.
             10 fn4-span-a usage comp-1.
       01 rm-fn-axles.
          05 fn-axle usage comp-2 occurs 16.
       01 rm-fn-spacings.
          05 fn-spacing usage comp-2 occurs 16.
       01 rm-fn-axles-f32.
          05 fn4-axle usage comp-1 occurs 16.
       01 rm-fn-spacings-f32.
          05 fn4-spacing usage comp-1 occurs 16.
       01 rm-fn-status usage binary-long signed.
       01 rm-fn-x usage comp-2.
       01 rm-fn-e usage comp-2.
       01 rm-fn-i usage comp-2.
       01 rm-fn-section usage comp-2.
       01 rm-fn-x-f32 usage comp-1.
       01 rm-fn-e-f32 usage comp-1.
       01 rm-fn-i-f32 usage comp-1.
       01 rm-fn-section-f32 usage comp-1.
       01 rm-fn-span-count usage binary-c-long unsigned.
       01 rm-fn-span-index usage binary-c-long unsigned.
       01 rm-fn-axle-count usage binary-c-long unsigned.
       01 rm-fn-spacing-count usage binary-c-long unsigned.
       01 rm-fn-span-ends.
          05 fn-ends occurs 16.
             10 fn-end-moment-left usage comp-2.
             10 fn-end-moment-right usage comp-2.
             10 fn-end-shear-left usage comp-2.
             10 fn-end-shear-right usage comp-2.
       01 rm-fn-span-ends-f32.
          05 fn4-ends occurs 16.
             10 fn4-end-moment-left usage comp-1.
             10 fn4-end-moment-right usage comp-1.
             10 fn4-end-shear-left usage comp-1.
             10 fn4-end-shear-right usage comp-1.
       01 rm-fn-length usage comp-2.
       01 rm-fn-length-f32 usage comp-1.
       01 rm-fn-kind usage binary-long unsigned.
       01 rm-fn-text usage pointer.
