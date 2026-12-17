\name{plate_k_compression}
\alias{plate_k_compression}
\alias{plate_k_compression_f32}
\title{plate k compression}
\description{Calls the C function rm_stability_plate_k_compression. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
plate_k_compression(alpha)
plate_k_compression_f32(alpha)
}
\arguments{
\item{alpha}{numeric, one number.}
}
\value{A list with k and m. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
