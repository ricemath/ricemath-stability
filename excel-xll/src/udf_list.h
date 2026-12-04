/* C name, Excel id, scalar shape, input names, help (consistent units). */
UDF(euler_load, EULER_LOAD, S3, "e,i,l_eff", "Euler load [force]; E [stress], I [length^4], effective length [length].")
UDF(euler_stress, EULER_STRESS, S2, "e,slenderness", "Euler stress [stress]; E [stress], slenderness [dimensionless].")
UDF(euler_slenderness, EULER_SLENDERNESS, S2, "e,stress", "Slenderness [dimensionless]; E and critical stress [stress].")
UDF(secant_max_stress, SECANT_MAX_STRESS, S4, "sigma,e,slenderness,ecc", "Maximum stress [stress]; sigma and E [stress], slenderness and eccentricity ratio [dimensionless].")
