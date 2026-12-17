      *> Records of ricemath_beams.h. Layout matches the C header on this ABI,
      *> including the padding a C compiler inserts. Field names that COBOL
      *> reserves (code, set, index, count, length) use an rm- or item- prefix.
       01 rm-beams-error-detail.
           05 rm-code usage binary-long signed.
           05 rm-set usage binary-long unsigned.
           05 rm-expected usage binary-double unsigned.
           05 rm-found usage binary-double unsigned.
           05 rm-index usage binary-double unsigned.
           05 rm-expected-value usage comp-2.
           05 rm-found-value usage comp-2.
           05 rm-field pic x(32).
           05 rm-reason pic x(128).
       01 rm-beams-beam.
           05 beam-kind usage binary-long unsigned.
           05 filler pic x(4).
           05 beam-arg usage comp-2 occurs 4 times.
       01 rm-beams-beam-f32.
           05 beam4-kind usage binary-long unsigned.
           05 beam4-arg usage comp-1 occurs 4 times.
       01 rm-beams-reactions.
           05 react-force-a usage comp-2.
           05 react-force-b usage comp-2.
           05 react-moment-a usage comp-2.
           05 react-moment-b usage comp-2.
       01 rm-beams-reactions-f32.
           05 react4-force-a usage comp-1.
           05 react4-force-b usage comp-1.
           05 react4-moment-a usage comp-1.
           05 react4-moment-b usage comp-1.
       01 rm-beams-response.
           05 resp-shear usage comp-2.
           05 resp-moment usage comp-2.
           05 resp-slope usage comp-2.
           05 resp-defl usage comp-2.
       01 rm-beams-response-f32.
           05 resp4-shear usage comp-1.
           05 resp4-moment usage comp-1.
           05 resp4-slope usage comp-1.
           05 resp4-defl usage comp-1.
       01 rm-beams-extremes.
           05 ext-moment-value usage comp-2.
           05 ext-moment-x usage comp-2.
           05 ext-defl-value usage comp-2.
           05 ext-defl-x usage comp-2.
       01 rm-beams-extremes-f32.
           05 ext4-moment-value usage comp-1.
           05 ext4-moment-x usage comp-1.
           05 ext4-defl-value usage comp-1.
           05 ext4-defl-x usage comp-1.
       01 rm-beams-load.
           05 load-kind usage binary-long unsigned.
           05 filler pic x(4).
           05 load-arg usage comp-2 occurs 4 times.
       01 rm-beams-load-f32.
           05 load4-kind usage binary-long unsigned.
           05 load4-arg usage comp-1 occurs 4 times.
       01 rm-beams-loaded-beam.
           05 lb-length usage comp-2.
           05 lb-supports usage binary-long unsigned.
           05 filler pic x(4).
           05 lb-loads usage pointer.
           05 lb-count usage binary-c-long unsigned.
       01 rm-beams-loaded-beam-f32.
           05 lb4-length usage comp-1.
           05 lb4-supports usage binary-long unsigned.
           05 lb4-loads usage pointer.
           05 lb4-count usage binary-c-long unsigned.
       01 rm-beams-moving-moment.
           05 mv-value usage comp-2.
           05 mv-section usage comp-2.
           05 mv-front usage comp-2.
       01 rm-beams-moving-moment-f32.
           05 mv4-value usage comp-1.
           05 mv4-section usage comp-1.
           05 mv4-front usage comp-1.
       01 rm-beams-span-load.
           05 sl-length usage comp-2.
           05 sl-w usage comp-2.
           05 sl-p usage comp-2.
           05 sl-a usage comp-2.
       01 rm-beams-span-load-f32.
           05 sl4-length usage comp-1.
           05 sl4-w usage comp-1.
           05 sl4-p usage comp-1.
           05 sl4-a usage comp-1.
       01 rm-beams-span-ends.
           05 se-moment-left usage comp-2.
           05 se-moment-right usage comp-2.
           05 se-shear-left usage comp-2.
           05 se-shear-right usage comp-2.
       01 rm-beams-span-ends-f32.
           05 se4-moment-left usage comp-1.
           05 se4-moment-right usage comp-1.
           05 se4-shear-left usage comp-1.
           05 se4-shear-right usage comp-1.
       01 rm-beams-stiffness-span.
           05 ss-length usage comp-2.
           05 ss-e usage comp-2.
           05 ss-i usage comp-2.
           05 ss-loads usage pointer.
           05 ss-count usage binary-c-long unsigned.
       01 rm-beams-stiffness-span-f32.
           05 ss4-length usage comp-1.
           05 ss4-e usage comp-1.
           05 ss4-i usage comp-1.
           05 filler pic x(4).
           05 ss4-loads usage pointer.
           05 ss4-count usage binary-c-long unsigned.
       01 rm-beams-span-solution.
           05 sol-force-a usage comp-2.
           05 sol-force-b usage comp-2.
           05 sol-moment-a usage comp-2.
           05 sol-moment-b usage comp-2.
           05 sol-defl-a usage comp-2.
           05 sol-slope-a usage comp-2.
           05 sol-defl-b usage comp-2.
           05 sol-slope-b usage comp-2.
       01 rm-beams-span-solution-f32.
           05 sol4-force-a usage comp-1.
           05 sol4-force-b usage comp-1.
           05 sol4-moment-a usage comp-1.
           05 sol4-moment-b usage comp-1.
           05 sol4-defl-a usage comp-1.
           05 sol4-slope-a usage comp-1.
           05 sol4-defl-b usage comp-1.
           05 sol4-slope-b usage comp-1.
