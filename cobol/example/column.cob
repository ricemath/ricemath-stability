      *> A steel column in newtons and metres: the Euler load, then a length that is not accepted.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COLUMN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath-stability-codes.cpy".
       01 E COMP-2 VALUE 200000000000.
       01 I COMP-2 VALUE 0.000008.
       01 L-EFF COMP-2 VALUE 3.
       01 ZERO-L COMP-2 VALUE 0.
       01 LOAD COMP-2.
       01 LOAD-KN PIC Z(5)9.9.
       01 RM-CODE USAGE SIGNED-INT.
       01 RM-DETAIL.
          COPY "ricemath-stability-detail.cpy".
       PROCEDURE DIVISION.
       MAIN.
           CALL "rm_stability_euler_load" USING BY VALUE E I L-EFF
               BY REFERENCE LOAD RM-DETAIL RETURNING RM-CODE
           END-CALL
           IF RM-CODE NOT = RM-STABILITY-OK
               DISPLAY "unexpected error"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           COMPUTE LOAD-KN ROUNDED = LOAD / 1000
           DISPLAY "Euler load: " FUNCTION TRIM(LOAD-KN) " kN"
      *> A length of zero is a status, and the program goes on.
           CALL "rm_stability_euler_load" USING BY VALUE E I ZERO-L
               BY REFERENCE LOAD RM-DETAIL RETURNING RM-CODE
           END-CALL
           IF RM-CODE NOT = RM-STABILITY-OK
      *> The C library ends the texts of the detail with a zero byte.
               INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
               INSPECT RM-DETAIL-REASON REPLACING ALL X"00" BY SPACE
               DISPLAY "Error: " FUNCTION TRIM(RM-DETAIL-REASON)
                   " in " FUNCTION TRIM(RM-DETAIL-FIELD)
           END-IF
           STOP RUN.
