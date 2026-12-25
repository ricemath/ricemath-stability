      *> A call the C library rejects gives a status; the process goes on.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ERRORS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath-stability-codes.cpy".
       01 FAILURES PIC 9(4) VALUE 0.
       01 E COMP-2 VALUE 200000000000.
       01 I COMP-2 VALUE 0.000008.
       01 L COMP-2 VALUE 3.
       01 ZERO-L COMP-2 VALUE 0.
       01 OUT COMP-2.
       01 OUT-F32 COMP-1.
       01 EF COMP-1 VALUE 200000000000.
       01 IF1 COMP-1 VALUE 0.000008.
       01 ZERO-F COMP-1 VALUE 0.
       01 RM-CODE USAGE SIGNED-INT.
       01 RM-KIND USAGE SIGNED-INT.
       01 RM-DETAIL.
          COPY "ricemath-stability-detail.cpy".
       01 RM-TEXT USAGE POINTER.
       01 RM-TEXT-BUFFER PIC X(40) BASED.
       PROCEDURE DIVISION.
       MAIN.
      *> Invalid input: kind 1, position 2 (l_eff), field name in detail.
           MOVE -1 TO OUT
           CALL "rm_stability_euler_load" USING BY VALUE E I ZERO-L
               BY REFERENCE OUT RM-DETAIL RETURNING RM-CODE
           END-CALL
           CALL "rm_stability_error_kind" USING BY VALUE RM-CODE
               RETURNING RM-KIND
           END-CALL
           INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
           IF RM-CODE NOT = 1 + 256 * 3 OR RM-KIND NOT = 1
              OR OUT NOT = -1
              OR FUNCTION TRIM(RM-DETAIL-FIELD) NOT = "l_eff"
               DISPLAY "invalid input: code " RM-CODE
               ADD 1 TO FAILURES
           END-IF
      *> The same call with the single-precision function.
           CALL "rm_stability_euler_load_f32" USING BY VALUE EF IF1
               ZERO-F BY REFERENCE OUT-F32 RM-DETAIL RETURNING RM-CODE
           END-CALL
           IF RM-CODE NOT = 1 + 256 * 3
               DISPLAY "invalid input f32: code " RM-CODE
               ADD 1 TO FAILURES
           END-IF
      *> A call that succeeds writes the result and clears the detail.
           CALL "rm_stability_euler_load" USING BY VALUE E I L
               BY REFERENCE OUT RM-DETAIL RETURNING RM-CODE
           END-CALL
           IF RM-CODE NOT = RM-STABILITY-OK OR OUT < 1754596
              OR OUT > 1754597 OR RM-DETAIL-SET NOT = 0
               DISPLAY "success: code " RM-CODE " load " OUT
               ADD 1 TO FAILURES
           END-IF
      *> A null detail pointer is allowed; a null output pointer is a status.
           CALL "rm_stability_euler_load" USING BY VALUE E I ZERO-L
               BY REFERENCE OUT BY VALUE 0 RETURNING RM-CODE
           END-CALL
           IF RM-CODE = RM-STABILITY-OK
               DISPLAY "null detail: code " RM-CODE
               ADD 1 TO FAILURES
           END-IF
           CALL "rm_stability_euler_load" USING BY VALUE E I L
               BY VALUE 0 BY REFERENCE RM-DETAIL RETURNING RM-CODE
           END-CALL
           CALL "rm_stability_error_kind" USING BY VALUE RM-CODE
               RETURNING RM-KIND
           END-CALL
           IF RM-KIND NOT = RM-STABILITY-NULL-POINTER
               DISPLAY "null out: code " RM-CODE
               ADD 1 TO FAILURES
           END-IF
      *> The name of a kind is a static C string.
           CALL "rm_stability_error_kind_name" USING BY VALUE RM-CODE
               RETURNING RM-TEXT
           END-CALL
           SET ADDRESS OF RM-TEXT-BUFFER TO RM-TEXT
           IF RM-TEXT-BUFFER(1:12) NOT = "null_pointer"
               DISPLAY "kind name: " RM-TEXT-BUFFER
               ADD 1 TO FAILURES
           END-IF
           CALL "rm_stability_version" RETURNING RM-TEXT END-CALL
           SET ADDRESS OF RM-TEXT-BUFFER TO RM-TEXT
           IF RM-TEXT-BUFFER(1:1) < "0" OR RM-TEXT-BUFFER(1:1) > "9"
               DISPLAY "version: " RM-TEXT-BUFFER
               ADD 1 TO FAILURES
           END-IF
           DISPLAY "errors: " FAILURES " failures"
           IF FAILURES > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       END PROGRAM ERRORS.
