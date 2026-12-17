\name{ltb_moment_monosymmetric}
\alias{ltb_moment_monosymmetric}
\alias{ltb_moment_monosymmetric_f32}
\title{ltb moment monosymmetric}
\description{Calls the C function rm_stability_ltb_moment_monosymmetric. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
ltb_moment_monosymmetric(e, g, iy, j, cw, beta_x, l)
ltb_moment_monosymmetric_f32(e, g, iy, j, cw, beta_x, l)
}
\arguments{
\item{e}{numeric, one number.}
\item{g}{numeric, one number.}
\item{iy}{numeric, one number.}
\item{j}{numeric, one number.}
\item{cw}{numeric, one number.}
\item{beta_x}{numeric, one number.}
\item{l}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
