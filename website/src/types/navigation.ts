export interface NavLink {
  title: string;
  href: string;
  external?: boolean;
  /** A page of this site that another app serves, such as /pricing. Needs a full page load, not client-side navigation. */
  outside?: boolean;
}

/** A titled column of links in the footer. */
export interface FooterGroup {
  title: string;
  links: NavLink[];
}
