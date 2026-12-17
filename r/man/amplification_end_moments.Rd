\name{amplification_end_moments}
\alias{amplification_end_moments}
\alias{amplification_end_moments_f32}
\title{amplification end moments}
\description{Calls the C function rm_stability_amplification_end_moments. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
amplification_end_moments(p, beta)
amplification_end_moments_f32(p, beta)
}
\arguments{
\item{p}{numeric, one number.}
\item{beta}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
