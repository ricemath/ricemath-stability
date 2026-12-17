\name{tangent_modulus_stress}
\alias{tangent_modulus_stress}
\alias{tangent_modulus_stress_f32}
\title{tangent modulus stress}
\description{Calls the C function rm_stability_tangent_modulus_stress. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
tangent_modulus_stress(e, sigma_02, n, slenderness)
tangent_modulus_stress_f32(e, sigma_02, n, slenderness)
}
\arguments{
\item{e}{numeric, one number.}
\item{sigma_02}{numeric, one number.}
\item{n}{numeric, one number.}
\item{slenderness}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
