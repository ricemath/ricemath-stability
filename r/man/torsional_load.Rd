\name{torsional_load}
\alias{torsional_load}
\alias{torsional_load_f32}
\title{torsional load}
\description{Calls the C function rm_stability_torsional_load. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
torsional_load(e, g, j, cw, l_z, r0)
torsional_load_f32(e, g, j, cw, l_z, r0)
}
\arguments{
\item{e}{numeric, one number.}
\item{g}{numeric, one number.}
\item{j}{numeric, one number.}
\item{cw}{numeric, one number.}
\item{l_z}{numeric, one number.}
\item{r0}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
