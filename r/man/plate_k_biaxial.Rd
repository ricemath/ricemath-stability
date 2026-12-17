\name{plate_k_biaxial}
\alias{plate_k_biaxial}
\alias{plate_k_biaxial_f32}
\title{plate k biaxial}
\description{Calls the C function rm_stability_plate_k_biaxial. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
plate_k_biaxial(alpha, phi)
plate_k_biaxial_f32(alpha, phi)
}
\arguments{
\item{alpha}{numeric, one number.}
\item{phi}{numeric, one number.}
}
\value{A list with k and m. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
